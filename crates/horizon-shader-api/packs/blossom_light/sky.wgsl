// A warm halo around a low sun that turns pink further out, and a deeper blue overhead by day.
fn sky(input: SkyInput) -> vec4<f32> {
    let d = input.direction;
    let toward = max(dot(d, frame.sun_direction), 0.0);
    let band = 1.0 - smoothstep(0.0, 0.45, abs(d.y));
    let evening = sun_low() * daylight() * (1.0 - frame.rain);
    let core = pow(toward, 8.0) * vec3<f32>(0.95, 0.33, 0.08);
    let blush = band * toward * toward * vec3<f32>(0.42, 0.10, 0.20);
    let overhead = smoothstep(0.1, 0.9, d.y) * daylight() * (1.0 - frame.rain);
    let base = input.color.rgb * mix(vec3<f32>(1.0), vec3<f32>(0.72, 0.84, 1.0), overhead);
    return vec4<f32>(base + (core * 0.6 + blush) * evening, 1.0);
}
