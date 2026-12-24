// A little more colour and a soft shoulder, so sunlit sand and snow keep their texture.
fn post(input: PostInput) -> vec4<f32> {
    var g = pow(max(input.color.rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
    g = mix(vec3<f32>(luminance(g)), g, 1.16);
    let over = max(g - vec3<f32>(0.8), vec3<f32>(0.0));
    g = min(g, vec3<f32>(0.8)) + over / (1.0 + over * 1.6);
    return vec4<f32>(pow(max(g, vec3<f32>(0.0)), vec3<f32>(2.2)), 1.0);
}
