use std::env;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::Duration;

use minisign_verify::{PublicKey, Signature};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use velopack::bundle::Manifest;
use velopack::sources::UpdateSource;
use velopack::{Error, VelopackAsset, VelopackAssetFeed};

pub(crate) struct ReleaseFeedSource {
    feed_url: String,
    package_url: String,
    feed_key: PublicKey,
    agent: Agent,
    received_bytes: Sender<u64>,
}

impl ReleaseFeedSource {
    const BASE_URL_VARIABLE: &str = "REACTIONLAB_UPDATE_URL";
    const DEFAULT_FEED_URL: &str = "https://github.com/Serhii-beep/ReactionLab/releases/latest/download";
    const DEFAULT_PACKAGE_URL: &str = "https://github.com/Serhii-beep/ReactionLab/releases/download/desktop-v{version}";
    const VERSION_PLACEHOLDER: &str = "{version}";
    const FEED_KEY: &str = include_str!("../release-feed.pub");
    const FEED_LIMIT_BYTES: u64 = 1024 * 1024;
    const SIGNATURE_LIMIT_BYTES: u64 = 4 * 1024;
    const CHUNK_BYTES: usize = 64 * 1024;
    const REPORT_BYTES: u64 = 256 * 1024;
    const CONNECT_SECONDS: u64 = 10;
    const READ_SECONDS: u64 = 30;
    const PATCHES_IN_SHARED_FOLDER: bool = cfg!(target_os = "linux");

    pub(crate) fn new(received_bytes: Sender<u64>) -> Result<Self, Error> {
        let feed_key = PublicKey::decode(Self::FEED_KEY)
            .map_err(|error| Error::Other(format!("The release feed's key can't be read: {error}.")))?;
        let configured = env::var(Self::BASE_URL_VARIABLE)
            .ok()
            .filter(|url| !url.is_empty())
            .map(|url| url.trim_end_matches('/').to_string());
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .timeout_connect(Some(Duration::from_secs(Self::CONNECT_SECONDS)))
            .timeout_per_read(Some(Duration::from_secs(Self::READ_SECONDS)))
            .build()
            .new_agent();

        Ok(Self {
            feed_url: configured.clone().unwrap_or_else(|| Self::DEFAULT_FEED_URL.to_string()),
            package_url: configured.unwrap_or_else(|| Self::DEFAULT_PACKAGE_URL.to_string()),
            feed_key,
            agent,
            received_bytes,
        })
    }

    fn report(&self, bytes: u64) -> Result<(), Error> {
        self.received_bytes
            .send(bytes)
            .map_err(|_| Error::Other("Nothing is listening to the download anymore.".to_string()))
    }

    fn fetch(&self, url: &str, limit_bytes: u64) -> Result<Vec<u8>, Error> {
        let mut response = self.agent.get(url).call()?;

        Ok(response.body_mut().with_config().limit(limit_bytes).read_to_vec()?)
    }

    fn verify(&self, feed_name: &str, feed: &[u8], signature_text: &[u8]) -> Result<(), Error> {
        let signature = std::str::from_utf8(signature_text)
            .ok()
            .and_then(|text| Signature::decode(text).ok())
            .ok_or_else(|| Error::Other("The release feed's signature can't be read.".to_string()))?;
        let signed_file = format!("file:{feed_name}");

        self.feed_key
            .verify(feed, &signature, false)
            .map_err(|_| Error::Other("The release feed's signature doesn't match its key.".to_string()))?;

        if !signature.trusted_comment().split('\t').any(|field| field == signed_file) {
            return Err(Error::Other(format!("The release feed's signature isn't for {feed_name}.")));
        }

        Ok(())
    }

    fn keep_usable_deltas(feed: &mut VelopackAssetFeed, running_version: &str) {
        let usable = !Self::PATCHES_IN_SHARED_FOLDER
            && feed
                .Assets
                .iter()
                .any(|asset| asset.Type.eq_ignore_ascii_case("Full") && asset.Version == running_version);

        if !usable {
            feed.Assets.retain(|asset| !asset.Type.eq_ignore_ascii_case("Delta"));
        }
    }
}

impl UpdateSource for ReleaseFeedSource {
    fn get_release_feed(
        &self,
        channel: &str,
        app: &Manifest,
        _staged_user_id: &str,
    ) -> Result<VelopackAssetFeed, Error> {
        let feed_name = format!("releases.{channel}.json");
        let feed = self.fetch(&format!("{}/{feed_name}", self.feed_url), Self::FEED_LIMIT_BYTES)?;
        let signature = self.fetch(&format!("{}/{feed_name}.minisig", self.feed_url), Self::SIGNATURE_LIMIT_BYTES)?;

        self.verify(&feed_name, &feed, &signature)?;

        let mut parsed: VelopackAssetFeed = serde_json::from_slice(&feed)?;

        Self::keep_usable_deltas(&mut parsed, &app.version.to_string());

        Ok(parsed)
    }

    fn download_release_entry(
        &self,
        asset: &VelopackAsset,
        local_file: &Path,
        _progress: Option<Sender<i16>>,
    ) -> Result<(), Error> {
        let package_url = self.package_url.replace(Self::VERSION_PLACEHOLDER, &asset.Version);
        let mut response = self.agent.get(format!("{package_url}/{}", asset.FileName)).call()?;
        let mut body = response.body_mut().with_config().limit(asset.Size).reader();
        let mut file = File::create(local_file)?;
        let mut chunk = vec![0; Self::CHUNK_BYTES];
        let mut unreported: u64 = 0;

        loop {
            let read = body.read(&mut chunk)?;

            if read == 0 {
                break;
            }

            file.write_all(&chunk[..read])?;
            unreported += read as u64;

            if unreported >= Self::REPORT_BYTES {
                self.report(unreported)?;
                unreported = 0;
            }
        }

        self.report(unreported)
    }
}
