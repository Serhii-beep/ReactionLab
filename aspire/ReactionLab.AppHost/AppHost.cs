const string SyntheticBuild = "synthetic-100k-1m";

var builder = DistributedApplication.CreateBuilder(args);

var completeVolume = string.Equals(builder.Configuration["CatalogVolume"], "complete", StringComparison.OrdinalIgnoreCase);

var postgres = builder.AddPostgres("postgres")
    .WithDataVolume("reactionlab-pgdata")
    .WithLifetime(ContainerLifetime.Persistent)
    .WithPgAdmin();

var catalogDatabase = postgres.AddDatabase("catalog-db", completeVolume ? "catalog_complete" : "catalog");
var identityDatabase = postgres.AddDatabase("identity-db", "identity");
var notificationsDatabase = postgres.AddDatabase("notifications-db", "notifications");

var gatewayClientSecret = builder.AddParameter(
    "gateway-client-secret",
    new GenerateParameterDefault { MinLength = 32, Special = false },
    secret: true,
    persist: true);

var notificationsClientSecret = builder.AddParameter(
    "notifications-client-secret",
    new GenerateParameterDefault { MinLength = 32, Special = false },
    secret: true,
    persist: true);

var cache = builder.AddRedis("cache")
    .WithDataVolume("reactionlab-redisdata")
    .WithLifetime(ContainerLifetime.Persistent)
    .WithRedisCommander();

var storage = builder.AddAzureStorage("storage")
    .RunAsEmulator(emulator => emulator
        .WithDataVolume("reactionlab-storagedata")
        .WithLifetime(ContainerLifetime.Persistent));

var blobs = storage.AddBlobs("blobs");
var gatewayKeyRing = storage.AddBlobContainer("gateway-key-ring");
var identityKeyRing = storage.AddBlobContainer("identity-key-ring");

var kafka = builder.AddKafka("kafka")
    .WithDataVolume("reactionlab-kafkadata")
    .WithLifetime(ContainerLifetime.Persistent)
    .WithKafkaUI();

IResourceBuilder<IResourceWithConnectionString> mail = builder.ExecutionContext.IsRunMode
    ? builder.AddMailPit("mail")
        .WithImageTag("v1.32.0")
        .WithDataVolume("reactionlab-maildata")
        .WithLifetime(ContainerLifetime.Persistent)
        .WithEndpoint("smtp", endpoint => endpoint.TargetHost = "127.0.0.1")
    : builder.AddConnectionString("mail");

var catalogMigrator = builder.AddProject<Projects.ReactionLab_Catalog_Migrator>("catalog-migrator")
    .WithReference(catalogDatabase, connectionName: "DefaultConnection")
    .WithReference(blobs)
    .WaitFor(catalogDatabase)
    .WaitFor(blobs);

if (completeVolume)
{
    var synthesizer = builder.AddProject<Projects.ReactionLab_CatalogBuilder>("catalog-synthesizer")
        .WithArgs("synthesize", "--upload", "--build", SyntheticBuild)
        .WithReference(blobs)
        .WaitFor(blobs);

    catalogMigrator
        .WithEnvironment("CatalogImport__Build", SyntheticBuild)
        .WaitForCompletion(synthesizer);
}

var catalog = builder.AddProject<Projects.ReactionLab_Catalog_Api>("catalog")
    .WithReference(catalogDatabase, connectionName: "DefaultConnection")
    .WithReference(cache, connectionName: "Redis")
    .WaitForCompletion(catalogMigrator)
    .WaitFor(cache);

var identityMigrator = builder.AddProject<Projects.ReactionLab_Identity_Migrator>("identity-migrator")
    .WithReference(identityDatabase, connectionName: "DefaultConnection")
    .WithReference(kafka)
    .WaitFor(identityDatabase)
    .WaitFor(kafka);

var identity = builder.AddProject<Projects.ReactionLab_Identity_Api>("identity")
    .WithReference(identityDatabase, connectionName: "DefaultConnection")
    .WithReference(kafka)
    .WithReference(identityKeyRing)
    .WaitFor(identityKeyRing)
    .WaitForCompletion(identityMigrator);

var notificationsMigrator = builder.AddProject<Projects.ReactionLab_Notifications_Migrator>("notifications-migrator")
    .WithReference(notificationsDatabase, connectionName: "DefaultConnection")
    .WaitFor(notificationsDatabase);

var notifications = builder.AddProject<Projects.ReactionLab_Notifications>("notifications")
    .WithReference(notificationsDatabase, connectionName: "DefaultConnection")
    .WithReference(kafka)
    .WithReference(identity)
    .WithReference(mail)
    .WithEnvironment("OpenId__ClientSecret", notificationsClientSecret)
    .WaitForCompletion(identityMigrator)
    .WaitForCompletion(notificationsMigrator);

builder.AddProject<Projects.ReactionLab_Notifications>("notifications-replay")
    .WithArgs("replay-dead-letters")
    .WithReference(notificationsDatabase, connectionName: "DefaultConnection")
    .WaitForCompletion(notificationsMigrator)
    .WithExplicitStart()
    .ExcludeFromManifest();

var identityReplay = builder.AddProject<Projects.ReactionLab_Identity_Api>("identity-replay", launchProfileName: null)
    .WithArgs("replay-dead-letters")
    .WithReference(identityDatabase, connectionName: "DefaultConnection")
    .WithReference(identityKeyRing)
    .WaitForCompletion(identityMigrator)
    .WithExplicitStart()
    .ExcludeFromManifest();

var gateway = builder.AddProject<Projects.ReactionLab_Gateway>("gateway")
    .WithReference(catalog)
    .WithReference(identity)
    .WithReference(cache)
    .WithReference(gatewayKeyRing)
    .WaitFor(cache)
    .WaitFor(gatewayKeyRing)
    .WithEnvironment("OpenId__ClientSecret", gatewayClientSecret)
    .WithExternalHttpEndpoints();

var gatewayAddress = gateway.GetEndpoint("https");
var identityAddress = identity.GetEndpoint("https");

gateway.WithEnvironment("OpenId__Issuer", gatewayAddress);

catalog
    .WithReference(identity)
    .WithEnvironment("OpenId__Issuer", gatewayAddress);

identity
    .WithEnvironment("OpenId__Issuer", gatewayAddress)
    .WithEnvironment("OpenId__BackchannelAddress", identityAddress);

identityReplay
    .WithEnvironment("OpenId__Issuer", gatewayAddress)
    .WithEnvironment("OpenId__BackchannelAddress", identityAddress);

notifications
    .WithEnvironment("OpenId__Issuer", gatewayAddress)
    .WithEnvironment("Mail__SiteUri", gatewayAddress);

identityMigrator
    .WithEnvironment("OpenId__Gateway__Secret", gatewayClientSecret)
    .WithEnvironment("OpenId__Gateway__RedirectUri", ReferenceExpression.Create($"{gatewayAddress}/signin-oidc"))
    .WithEnvironment(
        "OpenId__Gateway__PostLogoutRedirectUri",
        ReferenceExpression.Create($"{gatewayAddress}/signout-callback-oidc"))
    .WithEnvironment("OpenId__Notifications__Secret", notificationsClientSecret);

if (builder.Configuration["Identity:FirstPlatformAdminEmail"] is { Length: > 0 } firstPlatformAdminEmail)
{
    identityMigrator.WithEnvironment("Identity__FirstPlatformAdminEmail", firstPlatformAdminEmail);
}

if (builder.Configuration["Identity:BreakGlassPlatformAdminAccountId"] is { Length: > 0 } breakGlassAccountId)
{
    identityMigrator.WithEnvironment("Identity__BreakGlassPlatformAdminAccountId", breakGlassAccountId);
}

if (builder.ExecutionContext.IsRunMode)
{
    postgres.WithEndpoint("tcp", endpoint => endpoint.TargetHost = "127.0.0.1");
    cache.WithEndpoint("tcp", endpoint => endpoint.TargetHost = "127.0.0.1");

    gateway.WithEnvironment("ReverseProxy__Clusters__catalog__HttpRequest__ActivityTimeout", "01:00:00")
        .WithEnvironment("ReverseProxy__Clusters__identity__HttpRequest__ActivityTimeout", "01:00:00")
        .WithEnvironment(
            "ReverseProxy__Clusters__releases__Destinations__storage__Address",
            ReferenceExpression.Create($"{storage.Resource.BlobUriExpression}/devstoreaccount1/catalog-releases"));

    var demoPassword = builder.AddParameter(
        "demo-password",
        new GenerateParameterDefault { MinLength = 32, Special = false },
        secret: true,
        persist: true);

    identityMigrator
        .WithEnvironment("Identity__DemoPassword", demoPassword)
        .WithEnvironment("Messaging__CreateTopics", "true")
        .WithEnvironment("Messaging__AdminClient__BrokerAddressFamily", "V4");

    identity
        .WithEnvironment("Aspire__Confluent__Kafka__Producer__Config__BrokerAddressFamily", "V4")
        .WithEnvironment("Aspire__Confluent__Kafka__Consumer__Config__BrokerAddressFamily", "V4");

    identityReplay.WithEnvironment("ASPNETCORE_ENVIRONMENT", "Development");

    notifications
        .WithEnvironment("Mail__RequireTls", "false")
        .WithEnvironment("Aspire__Confluent__Kafka__Producer__Config__BrokerAddressFamily", "V4")
        .WithEnvironment("Aspire__Confluent__Kafka__Consumer__Config__BrokerAddressFamily", "V4");
}

await builder.Build().RunAsync();
