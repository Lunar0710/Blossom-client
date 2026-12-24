// The light both terrain and entities get: vanilla's own, with the sun taken out where
// something stands in its way, and block light in the colour of its source.
override shadows: bool = true;
override shadow_strength: f32 = 0.85;
override colored: f32 = 0.75;
override warmth: f32 = 0.6;

const TAPS = array<vec2<f32>, 8>(
    vec2<f32>(-0.33, -0.89), vec2<f32>(0.52, -0.62), vec2<f32>(-0.88, -0.16), vec2<f32>(0.11, -0.14),
    vec2<f32>(0.94, 0.09), vec2<f32>(-0.44, 0.47), vec2<f32>(0.39, 0.55), vec2<f32>(-0.09, 0.97),
);

// 1 where the sun (the moon by night) reaches the point, 0 in full shadow. The taps are turned
// by a noise of the pixel, which hides their pattern in a fine grain.
fn sun_reaches(position: vec3<f32>, normal: vec3<f32>, screen: vec2<f32>) -> f32 {
    if !shadows || frame.has_shadow == 0u {
        return 1.0;
    }
    let away = length(position.xz) / max(frame.shadow_distance, 1.0);
    let fade = smoothstep(0.75, 0.95, max(away, abs(position.y) / max(frame.shadow_distance, 1.0)));
    if fade >= 1.0 {
        return 1.0;
    }
    // Texels grow away from the middle, and so does the step off the surface.
    let texel = frame.shadow_center_texel * (1.0 + 3.0 * away);
    let p = shadow_position(position + normal * texel * 1.6 + frame.light_direction * texel * 0.6);
    let pixel = screen * frame.resolution;
    let turn = fract(52.9829189 * fract(dot(floor(pixel), vec2<f32>(0.06711056, 0.00583715)))) * 6.2831853;
    let s = sin(turn);
    let c = cos(turn);
    let radius = 1.7 / frame.shadow_resolution;
    var lit = 0.0;
    var taps = TAPS;
    for (var i = 0; i < 8; i++) {
        let t = taps[i];
        let offset = vec2<f32>(t.x * c - t.y * s, t.x * s + t.y * c) * radius;
        lit += textureSampleCompareLevel(shadow_map, shadow_sampler, p.xy + offset, p.z);
    }
    return mix(lit / 8.0, 1.0, fade);
}

// `lightmap` is vanilla's light colour, `light` the block and sky level, `facing` how much the surface
// faces the sun, `tint` the coloured block light there.
fn blossom_light(lightmap: vec3<f32>, light: vec2<f32>, facing: f32, reached: f32, tint: vec4<f32>) -> vec3<f32> {
    let day = daylight();
    let clear = 1.0 - max(frame.rain * 0.85, frame.thunder);
    // Under the open sky only: caves and rooms keep their light.
    let open = smoothstep(0.55, 0.95, light.y) * f32(frame.dimension == 0);
    let sun = facing * reached;

    let golden = mix(vec3<f32>(1.06, 1.0, 0.93), vec3<f32>(1.34, 0.92, 0.62), sun_low());
    let sunlit = mix(vec3<f32>(1.0), golden, warmth) * 1.38;
    let shaded = mix(vec3<f32>(1.0), vec3<f32>(0.36, 0.43, 0.58), shadow_strength);
    let by_day = mix(shaded, sunlit, sun);
    // The moon is faint: a hint of its shadow, no more.
    let by_night = mix(mix(vec3<f32>(1.0), vec3<f32>(0.62, 0.66, 0.78), shadow_strength), vec3<f32>(1.0, 1.03, 1.12), sun);
    var sky = mix(vec3<f32>(1.0), mix(by_night, by_day, day), open * clear);
    // A torch in the shade still lights it.
    let torch = light.x * light.x;
    sky = mix(sky, max(sky, vec3<f32>(1.0)), torch * 0.8);
    var lit = lightmap * sky;

    // The colour keeps the light's strength: brighter in one channel, darker in the others.
    let pure = pow(max(tint.rgb, vec3<f32>(0.0)), vec3<f32>(1.6));
    let hue = pure / max(luminance(pure), 0.01);
    let share = min(tint.a, 1.0) * colored * smoothstep(0.05, 0.75, light.x) * (1.0 - light.y * day * 0.85);
    lit *= mix(vec3<f32>(1.0), min(hue, vec3<f32>(2.6)), share);
    return lit;
}
