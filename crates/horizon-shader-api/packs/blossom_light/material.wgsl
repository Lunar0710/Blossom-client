fn material(input: MaterialInput) -> Surface {
    let plant = (input.tags & 1u) != 0u;
    // Leaves and grass let light through, so which way their quads face hardly matters.
    let facing = select(smoothstep(-0.02, 0.45, dot(input.normal, frame.light_direction)), 0.85, plant);
    var reached = 1.0;
    if facing > 0.0 && input.light.y > 0.5 {
        let off = select(input.normal, vec3<f32>(0.0, 1.0, 0.0), plant);
        reached = sun_reaches(input.position, off, input.screen);
    }
    let light = blossom_light(input.lightmap, input.light, facing, reached, block_light_color(input.position)) + input.colored_light;
    // The sides' shade is vanilla's, a little softer where the sun decides anyway.
    let shade = mix(input.shade, 1.0, 0.35 * daylight() * input.light.y);
    var color = input.albedo.rgb * input.tint.rgb * shade * input.ao * light;
    color += input.albedo.rgb * input.tint.rgb * luminance(input.albedo.rgb) * input.emission * 0.3;
    return Surface(vec4<f32>(color, input.albedo.a * input.tint.a));
}
