use crossterm::{
    cursor, execute, queue,
    event::{self, Event, KeyCode},
    style::{self, Color, Stylize},
    terminal,
};
use rand::Rng;
use std::io::{stdout, Write, Result};
use std::time::{Duration, Instant};
use std::f32::consts::TAU;

// Adjust to your heart's content
const TARGET_FPS: u64 = 60;
const TARGET_FRAME_TIME: Duration = Duration::from_nanos(1_000_000_000 / TARGET_FPS);
const FPS_AVG_SAMPLES: usize = 20;
const ANIMATION_SPEED: f32 = 5.0;
const THRESHOLD: u32 = 2500;

// Simple RGB distance
fn color_distance(a: (u8, u8, u8), b: (u8, u8, u8)) -> u32 {
    let dr = a.0 as i32 - b.0 as i32;
    let dg = a.1 as i32 - b.1 as i32;
    let db = a.2 as i32 - b.2 as i32;
    (dr * dr + dg * dg + db * db) as u32
}

fn main() -> Result<()> {
    let mut stdout = stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;

    let (width, height) = terminal::size()?;
    let plasma_height = (height as usize) * 2;
    let start_time = Instant::now();

    let mut frame = 0.0f32;
    let mut this_frame = Instant::now();
    let mut last_frame = TARGET_FRAME_TIME;
    let mut frame_times: Vec<f32> = Vec::with_capacity(FPS_AVG_SAMPLES);

    let mut rng = rand::thread_rng();
    let (f1, f2, f3) = (
        rng.gen_range(5.0..15.0),
        rng.gen_range(5.0..15.0),
        rng.gen_range(6.0..10.0),
    );
    let (d1, d2, d3, d4) = (
        rng.gen_range(-1.0..=1.0),
        rng.gen_range(-1.0..=1.0),
        rng.gen_range(-1.0..=1.0),
        rng.gen_range(-1.0..=1.0),
    );
    let phase = rng.gen_range(0.0..TAU);

    let chars = [' ', '░', '▒', '▓', '█', '█'];
    let mut xma = TARGET_FRAME_TIME.as_secs_f32();

    let sample = |fx: f32, fy: f32, t: f32| {
        let v = ((fx * f1 + t * d1).sin()
            + (fy * f2 + t * d2).sin()
            + ((fx * f1 + fy * f2 + t * d3) / 2.0).sin()
            + ((fx * fx + fy * fy).sqrt() * f3 + t * d4).sin())
            / 4.0;

        let n = ((v + 1.0) * 127.5) as u8;
        let hue = n as f32 / 255.0 * TAU + t + phase;

        (
            (hue.sin() * 127.5 + 127.5) as u8,
            ((hue + 2.09).sin() * 127.5 + 127.5) as u8,
            ((hue + 4.19).sin() * 127.5 + 127.5) as u8,
        )
    };

    loop {
        if frame_times.len() == FPS_AVG_SAMPLES {
            frame_times.remove(0);
        }
        frame_times.push(last_frame.as_secs_f32());
        let avg_frame_time = {
            frame_times.iter().sum::<f32>() / frame_times.len() as f32
        };
        xma = xma * 0.99 + last_frame.as_secs_f32() * 0.01;

        if event::poll(Duration::from_millis(0))?
            && let Event::Key(key) = event::read()?
                && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                    break;
                }

        for y in 0..height {
            queue!(stdout, cursor::MoveTo(0, y))?;

            for x in 0..width {
                let fx = x as f32 / width as f32;
                let t = frame;

                let top = sample(fx, (y * 2) as f32 / plasma_height as f32, t);
                let bottom = sample(fx, (y * 2 + 1) as f32 / plasma_height as f32, t);

                if color_distance(top, bottom) > THRESHOLD {
                    queue!(
                        stdout,
                        style::PrintStyledContent(
                            "▀"
                                .with(Color::Rgb {
                                    r: top.0,
                                    g: top.1,
                                    b: top.2
                                })
                                .on(Color::Rgb {
                                    r: bottom.0,
                                    g: bottom.1,
                                    b: bottom.2
                                })
                        )
                    )?;
                } else {
                    let intensity = (top.0 as u32 + top.1 as u32 + top.2 as u32) as f32 / 3.0;
                    let boosted = ((intensity / 255.0).powf(0.75) * 255.0) as usize;
                    let idx = boosted * (chars.len() - 1) / 255;

                    queue!(
                        stdout,
                        style::PrintStyledContent(
                            chars[idx].with(Color::Rgb { r: top.0, g: top.1, b: top.2 })
                        )
                    )?;
                }
            }
        }

        let info = format!(
            " PLASMA WAVE | FPS: {:.1} | Time: {:.1}s | Press Q to exit ",
            avg_frame_time.recip(),
            start_time.elapsed().as_secs_f32()
        );
        queue!(
            stdout,
            cursor::MoveTo((width - info.len() as u16) / 2, height - 1),
            style::PrintStyledContent(info.black().on_white())
        )?;
        stdout.flush()?;


        // Measure this frame's time and adjust sleep to hit target
        let render_time = this_frame.elapsed();
        let target_time = TARGET_FRAME_TIME.as_secs_f32();
        let error = xma - target_time;
        let adjusted_sleep = target_time - render_time.as_secs_f32() - error;

        if adjusted_sleep > 0.0 {
            std::thread::sleep(Duration::from_secs_f32(adjusted_sleep));
        }

        frame += last_frame.as_secs_f32() * ANIMATION_SPEED;
        last_frame = this_frame.elapsed();
        this_frame = Instant::now();
    }

    execute!(stdout, cursor::Show, terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(())
}
