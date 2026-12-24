fn entity(input: EntityInput) -> Surface {
    let base = input.albedo.rgb * input.tint.rgb * input.shade;
    let gamma = vec3<f32>(1.0 / 2.2);
    let flashed = pow(mix(pow(base, gamma), pow(input.overlay.rgb, gamma), input.overlay.a), vec3<f32>(2.2));
    var light = input.lightmap;
    // Glowing eyes and particles keep vanilla's light.
    if !input.full_light && input.kind != 4u {
        let hand = input.kind == 3u;
        let facing = select(smoothstep(-0.2, 0.5, dot(input.normal, frame.light_direction)), 0.7, hand);
        let at = select(input.position, vec3<f32>(0.0), hand);
        let reached = sun_reaches(at, select(input.normal, vec3<f32>(0.0, 1.0, 0.0), hand), input.screen);
        light = blossom_light(light, input.light, facing, reached, vec4<f32>(0.0));
    }
    return Surface(vec4<f32>(flashed * (light + input.colored_light), input.albedo.a * input.tint.a));
}
