fn obstacle_velocity(place: vec3<f32>, flow: vec3<f32>) -> vec3<f32> {
    var result = flow;

    for (var index = 0; index < i32(settings.origin.w); index++) {
        let offset = place - settings.obstacle_places[index].xyz;
        let radius = settings.obstacle_places[index].w;
        let inside = 1.0 - smoothstep(radius * 0.8, radius * 1.15, length(offset));

        result = mix(result, settings.obstacle_velocities[index].xyz, inside);
    }

    return result;
}
