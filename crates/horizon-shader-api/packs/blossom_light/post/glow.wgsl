// A halo around what is really bright: two rings of taps in golden steps, scaled with the picture's height.
override glow: f32 = 0.3;

fn bright(uv: vec2<f32>) -> vec3<f32> {
    let c = min(textureSampleLevel(previous, linear_sampler, uv, 0.0).rgb, vec3<f32>(3.0));
    // The day's sky is bright all over and would wash the picture out.
    let sky = select(1.0, 0.2, depth_at(uv) == 0.0);
    return c * smoothstep(0.7, 1.3, luminance(c)) * sky;
}

fn post(input: PostInput) -> vec4<f32> {
    if glow <= 0.0 {
        return input.color;
    }
    let unit = frame.resolution.y / 720.0 / frame.resolution;
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 16; i++) {
        let angle = f32(i) * 2.3999632;
        let radius = sqrt((f32(i) + 0.5) / 16.0) * 11.0;
        sum += bright(input.uv + vec2<f32>(cos(angle), sin(angle)) * radius * unit) * (1.0 - radius / 14.0);
    }
    return vec4<f32>(input.color.rgb + sum * glow / 8.0, 1.0);
}
