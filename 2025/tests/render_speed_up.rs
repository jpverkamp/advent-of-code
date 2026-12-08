aoc::main!(test);

#[aoc::register_render(speed_up = true, speed_up_delay = 3)]
fn delayed(_input: &str) {}

#[aoc::register_render(speed_up = true, sample = 1)]
fn explicit_sample(_input: &str) {}

#[aoc::register_render]
fn default_sampling(_input: &str) {}

#[test]
fn delay_captures_first_frames_and_then_speeds_up() {
    use __aoc_render_module_delayed::*;

    for frame in 0..10 {
        aoc::render_frame!(1, 1, |_, _| (frame, 0, 0));
    }
    let captured: Vec<_> = __aoc_render_frames_take()
        .iter()
        .map(|frame| frame.get_pixel(0, 0)[0])
        .collect();
    assert_eq!(captured, [0, 1, 2, 3, 4, 6, 9]);
}

#[test]
fn explicit_sample_one_speeds_up_and_forced_frames_render() {
    use __aoc_render_module_explicit_sample::*;

    for frame in 0..6 {
        if frame == 3 {
            aoc::render_frame!(1, 1, |_, _| (frame, 0, 0), force = true);
        } else {
            aoc::render_frame!(1, 1, |_, _| (frame, 0, 0));
        }
    }
    let captured: Vec<_> = __aoc_render_frames_take()
        .iter()
        .map(|frame| frame.get_pixel(0, 0)[0])
        .collect();
    assert_eq!(captured, [0, 1, 3, 4]);
}

#[test]
fn default_without_speed_up_renders_every_frame() {
    use __aoc_render_module_default_sampling::*;

    for frame in 0..6 {
        aoc::render_frame!(1, 1, |_, _| (frame, 0, 0));
    }
    assert_eq!(__aoc_render_frames_take().len(), 6);
}