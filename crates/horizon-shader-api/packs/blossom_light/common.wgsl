fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, frame.luminance);
}

// 1 while the sun is up in the Overworld, fading out around the horizon.
fn daylight() -> f32 {
    return select(0.0, smoothstep(-0.08, 0.12, frame.sun_direction.y), frame.dimension == 0);
}

// 1 when the sun is on the horizon, 0 from a third of the way up.
fn sun_low() -> f32 {
    return 1.0 - smoothstep(0.0, 0.42, abs(frame.sun_direction.y));
}
