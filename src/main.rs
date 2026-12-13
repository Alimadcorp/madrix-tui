// madrix-tui
// rewrite of the p5js game Madrix (https://alimad.itch.io/madrix)
// written by Muhammad Ali
// December 10th, 2026
// github: https://github.com/Alimadcorp/madrix-tui

// bring ratatui and crossterm items into scope
use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers}};
use ratatui::{
    DefaultTerminal, Frame, buffer::Buffer, layout::Rect, style::{Color, Modifier, Style}, widgets::Widget,
};
use spectrum_analyzer::{FrequencyLimit, samples_fft_to_spectrum, scaling::divide_by_N, windows::hann_window};
// bring math and time utilities into scope
use std::{collections::VecDeque, env, f64::consts::PI, fs::{self, File}, io::{self, BufReader, Write}, path::PathBuf, sync::{Arc, Mutex}, time::{Duration, Instant}};
// import rodio for music
use rodio::{Decoder, DeviceSinkBuilder, Player, Source};

// good morning gng :3c

const ALL_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-=!@#$%^&*()_+[];',./{}:<>?`~"; // characters in matrix mode
const PLAY_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,/"; // characters in play mode (less to make the game easier)
const INTRO_STRINGS: [&str; 3] = [
    "Alimad Interactive Entertainment Presents",
    "The Madrix",
    "Type play and press enter to begin",
];

#[derive(Clone, Copy)]
struct TrailCell {
    ch: char,
    brightness: f32,
    color: Color
}

#[derive(Clone)]
struct Output {
    content: String,
    y: f64,
    speed: f64,
}

struct Drop {
    x: usize,
    y: f64,
    ch: char,
    speed: f64,
    kind: u8, // 0 = normal, 1 = cyan shield-repair drop
}

struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    b: f64
}

struct Explosion {
    particles: Vec<Particle>,
    deletee: bool,
    color: Color
}

// propagating characters
// the ones that uh
// the ones that appear as clones of the command we type, below it
struct PropChar {
    x: usize,
    y: f64,
    ch: char
}

// incoming audio
struct AudioTap<S> {
    decoder: S,
    samples: Arc<Mutex<(VecDeque<f32>, VecDeque<f32>)>>, // an exclusive, shared vector deque of floats
    channels: u16, // channels, either 1 (mono) or 2 (stereo)
    // in case of 2 channesl, we read samples in alternating order
    i_channel: u16, // which channel is the current sample of
    acc: f32 // accumulator to sum up both channels in case of mono
}

// storing the game state
struct Game {
    exit: bool, // instantly exits when set to true
    w: usize, // terminal width (as the game is fullscreen)
    h: usize, // height

    // two arrays for raindrops
    raindrops: Vec<f64>,
    raindrops2: Vec<f64>,
    // two for speed :)
    speeds: Vec<f64>,
    speeds2: Vec<f64>,
    // 1D array representing the entire grid
    // every cell has its own set character, that fades out as time passes
    trails: Vec<TrailCell>,

    // target fps
    fps: u64,

    bg_color: (u8, u8, u8), // background color
    fg_color: (u8, u8, u8), // text color
    fade_rate: f32, // rate at which characters fade
    speed: f64, // speed of falling characters in matrix mode
    /// 1: matrix, 2: play mode, 0: intro
    layer: i8,
    sdev: f64, // speed deviation
    range: Vec<char>, // range of characters currently selected,
    playrange: Vec<char>,

    // the user can type commands
    // when not in play mode, hence store that command
    // and as they type, the characters clone downwards, this is stored too
    command: Vec<char>,
    prev_commands: Vec<Vec<char>>, // array of character strings
    rollback: usize, // how far back have we scrolled in prev commands
    char_prog: Vec<PropChar>,
    // cursor stuff
    cursor_pos: usize,
    cursor_visible: bool,
    cursor_timer: Instant,
    outputs: Vec<Output>, // command outputs propagating downwards
    tick: u128,
    /// 0: all, 1: dont draw falling characters, 2: dont draw command outputs, 3: dont draw either
    visible: u8,
    score: u64,
    lscore: u64,
    hscore: u64,
    playing: bool,
    explosions: Vec<Explosion>,
    drops: Vec<Drop>,
    shields: Vec<f64>,

    // fields for playmode
    spawn_timer: f64,
    spawn_delay: f64,
    min_delay: f64,
    drop_vel: f64,
    max_speed: f64,
    g_rd: f64,
    g_rs: f64,
    intro_elapsed: f64,
    intro_drops: Vec<f64>,
    done1: bool,
    done2: bool,
    
    // music related
    mus_playing: bool,
    mus_file: String,
    mus_time: f64,
    mus_duration: f64,
    mus_volume: f32,
    mus_sample_rate: u32,
    mus_samples: Option<Arc<Mutex<(VecDeque<f32>, VecDeque<f32>)>>>,
    mus_bands: Vec<u64>, // left
    mus_bands2: Vec<u64>, // right
    mus_stream: Option<rodio::MixerDeviceSink>,
    mus_sink: Option<Player>,
    mus_visible: bool,
    mus_mode: bool,
    mus_rad_l: Vec<f64>, // radii for circles
    mus_rad_r: Vec<f64>,
}

impl Game {
    // constructor
    fn new(w: usize, h:usize) -> Self {
        let mut game = Self {
            exit: false,
            w, h,
            raindrops: Vec::new(),
            raindrops2: Vec::new(),
            speeds: Vec::new(),
            speeds2: Vec::new(),
            trails: Vec::new(),
            fps: 60,
            bg_color: (0, 0, 0),
            fg_color: (0, 255, 0),
            fade_rate: 20.0 / 255.0,
            speed: 0.5,
            sdev: 0.5,
            range: ALL_CHARS.chars().collect(), // &str to character vector
            playrange: PLAY_CHARS.chars().collect(), // &str to character vector
            command: Vec::new(),
            // we will sort prev_commands by adding the freshmost ones at the start
            prev_commands: Vec::new(),
            rollback: 0, // 0: fresh command
            // greater than 0 (i) => prev_commands[i - 1]
            char_prog: Vec::new(),
            cursor_pos: 0,
            cursor_visible: true,
            cursor_timer: Instant::now(),
            layer: 0, // 1: matrix, 2: play mode, 0: intro
            outputs: Vec::new(),
            tick: 0,
            visible: 0,
            hscore: Self::load(),
            score: 0,
            lscore: 0,
            playing: false,
            explosions: Vec::new(),
            drops: Vec::new(),
            shields: Vec::new(),
            spawn_timer: 180.0,
            spawn_delay: 60.0,
            min_delay: 12.0,
            drop_vel: 0.1,
            max_speed: 1.3,
            g_rd: 0.6,
            g_rs: 0.001,
            intro_elapsed: 0.0,
            intro_drops: Vec::new(),
            done1: false,
            done2: false,
            mus_playing: false,
            mus_file: "".to_string(),
            mus_time: 0.0,
            mus_duration: 0.0,
            mus_volume: 1.0,
            mus_sample_rate: 0,
            mus_sink: None,
            mus_stream: None,
            mus_bands: Vec::new(),
            mus_bands2: Vec::new(),
            mus_visible: false,
            mus_samples: None,
            mus_mode: false,
            mus_rad_l: Vec::new(),
            mus_rad_r: Vec::new(),
        };
        game.resize(w, h);
        game
    }

    // file storage
    fn score_path() -> Option<PathBuf> {
        // ok so this will theoretically work on windows
        if let Ok(appdata) = env::var("APPDATA") {
            if !appdata.is_empty() {
                return Some(PathBuf::from(appdata).join("madrix-tui").join("highscore"));
            }
        }
        // for linux
        if let Ok(xdg) = env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() { return Some(PathBuf::from(xdg).join("madrix-tui").join("highscore")); }
        }
        env::var("HOME").or_else(|_| env::var("USERPROFILE")).ok().map(|home| PathBuf::from(home).join(".madrix_highscore"))
    }

    fn load() -> u64 {
        Self::score_path().and_then(|p| fs::read_to_string(p).ok()).and_then(|s| s.trim().parse().ok()).unwrap_or(0)
    }

    fn save(&self) {
        if let Some(p) = Self::score_path() { let _ = fs::write(p, self.hscore.to_string()); }
    }

    // helper funtions
    fn crandom(pool: &[char], x: usize, y: usize, o: u128) -> char {
        if pool.is_empty() {
            return ' ';
        }
        // random seeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeed because
        // we dont want teh function to return random values when called on the same address
        // but we rotate the seed too, by changing the global tick
        let b = (((o + (x as u128)) / 128) as usize) ^ (((o / 128) >> 64) as usize); // convert o to useize ba bitshift
        let mut h = x.wrapping_mul(0x9E37_79B9)
            ^ y.wrapping_mul(0x85EB_CA6B)
            ^ b.wrapping_mul(0xC2B2_AE35);
        h ^= h >> 16;
        pool[(h) % pool.len()]
    }

    fn trail_set(&mut self, x: usize, y: usize, ch: char, color: Color, brightness: f32) {
        if x < self.w && y < self.h {
            let idx = y * self.w + x;
            self.trails[idx] = TrailCell {
                ch,
                brightness,
                color
            };
        }
    }

    fn parse_rgb(param: &str) -> Option<(u8, u8, u8)> {
        let nums: Vec<&str> = param.split(',').collect();
        if nums.len() != 3 { 
            return None; 
        }
        let r = nums[0].trim().parse::<u8>().ok()?;
        let g = nums[1].trim().parse::<u8>().ok()?;
        let b = nums[2].trim().parse::<u8>().ok()?;
        Some((r, g, b))
    }

    // tuple to color
    fn t2c(&self, i: (u8, u8, u8)) -> Color {
        Color::Rgb(i.0, i.1, i.2)
    }

    fn dim_color(&self, color: Color, step: u16) -> Color {
        let step = step.min(12);
        let inv = 12 - step;
        match color {
            Color::Rgb(r, g, b) => Color::Rgb(
                ((self.bg_color.0 as u16 * inv + r as u16 * step) / 12) as u8,
                ((self.bg_color.1 as u16 * inv + g as u16 * step) / 12) as u8,
                ((self.bg_color.2 as u16 * inv + b as u16 * step) / 12) as u8,
            ),
            other => other,
        }
    }

    fn spawn_explosion(&mut self, x: f64, y: f64, count: usize, color: Color) {
        let particles = (0..count)
            .map(|i| Particle {
                x,
                y,
                vx: ((i as f64 / count.max(1) as f64) * PI * 2.0).cos() * ((1.0 + fastrand::f64() * 4.0) * 0.15),
                vy: ((i as f64 / count.max(1) as f64) * PI * 2.0).sin() * ((1.0 + fastrand::f64() * 4.0) * 0.09),
                b: 255.0
            })
            .collect();
        self.explosions.push(Explosion {
            particles,
            deletee: false,
            color,
        });
    }

    fn lose(&mut self) {
        self.playing = false;
        self.drops.clear();
        self.spawn_timer = 180.0;
        self.spawn_delay = 60.0;
        self.drop_vel = 0.1;
        let msg = if self.score > self.hscore {
            self.hscore = self.score;
            self.save();
            format!("New High Score: {}", self.score)
        } else {
            format!("Ye scored: {} (Best: {})", self.score, self.hscore)
        };

        self.outputs.push(Output {
            content: msg,
            y: -2.0,
            speed: 0.2,
        });
    }

    // music loader 
    fn play_music(&mut self, file: &str) -> Result<(), Box<dyn std::error::Error>> {
        let w = self.w;
        if let Some(old) = self.mus_sink.take() { old.stop(); } // stop any previous sinks
        let samples = Arc::new(Mutex::new((
            VecDeque::from(vec![0.0_f32; 2048]),
            VecDeque::from(vec![0.0_f32; 2048]),
        )));
        // create sink and stream
        if self.mus_stream.is_none() {
            self.mus_stream = Some(DeviceSinkBuilder::open_default_sink()?);
        }
        let stream = self.mus_stream.as_ref().unwrap();
        let sink = Player::connect_new(stream.mixer());
        sink.set_volume(self.mus_volume);

        let f = BufReader::new(File::open(file)?);
        let d = Decoder::new(f)?;
        self.mus_sample_rate = d.sample_rate().get();
        self.mus_duration = d.total_duration().map_or(0.0, |dr| dr.as_secs_f64());
        self.mus_samples = Some(Arc::clone(&samples));
        self.mus_bands = vec![0; w];
        self.mus_bands2 = vec![0; w];
        self.mus_bands = vec![0; w];
        // tap into the stream
        let tapped = AudioTap::new(d, Arc::clone(&samples));
        // play the stream
        sink.append(tapped);
        self.mus_file = file.to_string();
        self.mus_time = 0.0;
        self.mus_playing = true;
        self.mus_visible = true;
        self.mus_sink = Some(sink);
        Ok(())
    }

    // music player 
    fn mus_update(&mut self) {
        // every frame, we BufRead the file on disk,
        // decode it into PCM (a stream of floats, -1.0 to 1.0),
        // these floats are called samples, and are..
        // alternating between left and right speaker
        // per second we pull (sample_rate * 2) samples 
        // AudioTap it, and then Sink it
        if let Some(sink) = &self.mus_sink {
            self.mus_time = sink.get_pos().as_secs_f64();
            if sink.empty() {
                self.mus_playing = false;
                self.mus_bands.fill(0);
                self.mus_bands2.fill(0);
                return;
            }
        } else {
            self.mus_bands.fill(0);
            self.mus_bands2.fill(0);
            return;
        }

        if !self.mus_playing {
            let mut active = false;
            for b in self.mus_bands.iter_mut().chain(self.mus_bands2.iter_mut()) {
                *b = b.saturating_sub(4);
                if *b > 0 { active = true; }
            }
            if !active { self.mus_visible = false; }
            return;
        }

        let (snap_l, snap_r): (Vec<f32>, Vec<f32>) = if let Some(samples) = &self.mus_samples {
            if let Ok(buf) = samples.try_lock() {
                (buf.0.iter().copied().collect(), buf.1.iter().copied().collect())
            } else { return; }
        } else { return; };

        self.mus_bands = self.mus_compute(&snap_l, self.mus_sample_rate).into_iter().map(|(_, v)| v).collect();
        self.mus_bands2 = self.mus_compute(&snap_r, self.mus_sample_rate).into_iter().map(|(_, v)| v).collect();
    }

    // waveform analyzer
    fn mus_compute(&self, snap: &[f32], sample_rate: u32) -> Vec<(&'static str, u64)> {
        let n: u32 = self.w.max(1) as u32;
        let min: f32 = 20.0;
        let max: f32 = 10000.0;
        let r: f32 = (max / min).powf(1.0 / (n as f32));

        let bands: Vec<(&str, f32, f32)> = (0..n)
            .map(|i| {
                let low = min * r.powi(i as i32);
                ("", low, low * r)
            })
            .collect();

        if snap.len() < 2048 {
            return bands.iter().map(|(label, _, _)| (*label, 0)).collect();
        }

        let window = hann_window(&snap[snap.len() - 2048..]);
        let Ok(spectrum) = samples_fft_to_spectrum(
            &window,
            sample_rate,
            FrequencyLimit::Range(min.into(), max.into()),
            Some(&divide_by_N),
        ) else {
            return bands.iter().map(|(label, _, _)| (*label, 0)).collect();
        };

        let mut vals: Vec<u64> = bands
            .iter()
            .map(|&(_, low, high)| {
                let mut sum = 0.0_f32;
                let mut count = 0_u32;
                for (freq, val) in spectrum.data() {
                    let f = freq.val();
                    if f >= low && f < high {
                        sum += val.val();
                        count += 1;
                    }
                }
                let avg = if count > 0 { sum / count as f32 } else { 0.0 };
                if avg > 1e-6 {
                    ((20.0 * avg.log10() + 70.0) * 1.4).clamp(0.0, 100.0) as u64
                } else {
                    0
                }
            })
            .collect();

        // interpolation for zero values
        let mut i = 0;
        while i < vals.len() {
            if vals[i] == 0 {
                let start = i;
                while i < vals.len() && vals[i] == 0 {
                    i += 1;
                }
                if start > 0 && i < vals.len() {
                    let (v0, v1) = (vals[start - 1] as f64, vals[i] as f64);
                    let span = (i - start + 1) as f64;
                    for (k, slot) in vals[start..i].iter_mut().enumerate() {
                        let t = (k + 1) as f64 / span;
                        *slot = (v0 + (v1 - v0) * t).round() as u64;
                    }
                }
            } else {
                i += 1;
            }
        }

        bands.iter().zip(vals).map(|((label, _, _), v)| (*label, v)).collect()
    }

    fn music(&mut self, play: bool) {
        self.mus_playing = play;
        if let Some(sink) = &mut self.mus_sink {
            if play {
                sink.play();
                self.mus_playing = true;
                self.mus_visible = true;
            } else {
                self.mus_playing = false;
                sink.pause();
            }
        }
    }

    fn vol(&mut self, volume: u8) {
        let v = (volume as f32) / 100.0;
        self.mus_volume = v * v;
        if let Some(sink) = &mut self.mus_sink {
            sink.set_volume(self.mus_volume);
        }
    }

    // main loop
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        // this is the uh main run function
        // before drawing, we calculate deltaTime
        let mut last_frame = Instant::now();

        // then we begin zhe game loop
        while !self.exit {
            let now = Instant::now();
            // deltaTime is duration since last frame
            let delta = now.duration_since(last_frame).as_secs_f64();
            last_frame = now; // till next frame
            self.tick = self.tick.wrapping_add(1);

            // call update
            // delta * self.fps is the time factor
            // it is the amount by which the game
            // should slow down or speed up
            self.update(delta * (self.fps as f64));

            // now call draw, with deltaTime passed
            terminal.draw(|frame| self.draw(frame))?;

            // wait for events
            let budget = Duration::from_secs_f64(1.0 / self.fps.max(1) as f64);
            loop {
                let elapsed = now.elapsed();
                if elapsed >= budget {
                    break;
                }
                if event::poll(budget - elapsed)? {
                    self.handle_event(event::read()?)?;
                } else {
                    break;
                }
            }
        }
        Ok(())
    }

    // this is the main update() function
    // reinterpret of draw() from the p5js program
    fn update(&mut self, tfactor: f64) {
        self.mus_update();

        // first of all, reduce brightness of all cells
        for cell in &mut self.trails {
            if cell.brightness > 0.0 {
                cell.brightness = (cell.brightness - self.fade_rate * (tfactor as f32)).max(0.0);
            }
        }

        // diffuse excess brightness to neighbors in play mode
        if self.layer == 2 {
            let mut next = self.trails.clone();
            for y in 0..self.h {
                for x in 0..self.w {
                    let idx = y * self.w + x;
                    let src = self.trails[idx];
                    if src.brightness > 1.0 {
                        let excess = (src.brightness - 1.0) * 0.4;
                        next[idx].brightness -= excess;

                        for (dx, dy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                            let nx = x as isize + dx;
                            let ny = y as isize + dy;
                            if nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h {
                                let nidx = (ny as usize) * self.w + (nx as usize);
                                let share = excess * (0.15 + fastrand::f32() * 0.2);
                                next[nidx].brightness += share;
                                next[nidx].ch = src.ch;
                                next[nidx].color = src.color;
                            }
                        }
                    }
                }
            }
            self.trails = next;
        }

        let fg = self.t2c(self.fg_color);
        self.lscore = (self.score + self.lscore) / 2;
        if self.score.saturating_sub(self.lscore) == 1 { self.lscore = self.score; }
        if self.layer == 0 {
            self.intro_elapsed += (tfactor / (self.fps as f64)) * 1000.0;

            // selector to check which stafe we at
            let stage = if self.intro_elapsed < 3000.0 {
                Some(0)
            } else if self.intro_elapsed < 6000.0 {
                if !self.done1 {
                    self.intro_drops.fill(0.0);
                    self.done1 = true;
                }
                Some(1)
            } else if self.intro_elapsed < 9000.0 {
                if !self.done2 {
                    self.intro_drops.fill(0.0);
                    self.done2 = true;
                }
                Some(2)
            } else { self.layer = 1; None };

            // select a string, center it
            if let Some(i) = stage {
                let icars: Vec<char> = INTRO_STRINGS[i].chars().collect();
                let beginx = self.w.saturating_sub(icars.len()) / 2;
                let maxy = (self.h / 2) as f64;
                for d in 0..self.intro_drops.len() {
                    self.intro_drops[d] += 0.5 * tfactor;
                    if d < icars.len() {
                        let y = (self.intro_drops[d] + self.raindrops[d] / 10.0)
                            .clamp(0.0, maxy) as usize;
                        self.trail_set(beginx + d, y, icars[d], fg, 1.0);
                    }
                }
            }
        } else if self.layer == 1 || self.visible < 3 {
            // rendering the music
            if self.mus_playing && self.layer == 1 {
                    let (h, w, sm) = (self.h.saturating_sub(1) as f64, self.w, (0.35 * tfactor).clamp(0.05, 0.85));
                if !self.mus_mode {
                    let s = (h * 0.9) / 100.0;
                    for i in 0..w {
                        let b1 = self.mus_bands.get(i.max(1)).copied().unwrap_or(0) as f64;
                        let b2 = self.mus_bands2.get((w - i - 1).max(1)).copied().unwrap_or(0) as f64;

                        let (p1, p2) = (self.raindrops[i].clamp(0.0, h), self.raindrops2[i].clamp(0.0, h));
                        let (c1, c2) = (p1 + ((b1 * s).clamp(0.0, h) - p1) * sm, p2 + ((h - b2 * s).clamp(0.0, h) - p2) * sm);
                        self.raindrops[i] = c1;
                        self.raindrops2[i] = c2;

                        let (y0, y1, y2, y3) = (p1.round() as usize, c1.round() as usize, p2.round() as usize, c2.round() as usize);
                        for y in y0.min(y1)..=y0.max(y1) {
                            self.trail_set(i, y, Self::crandom(&self.range, i, y, self.tick), fg, if y == y1 { 1.0 } else { 0.9 });
                        }
                        for y in y2.min(y3)..=y2.max(y3) {
                            self.trail_set(i, y, Self::crandom(&self.range, i, y, self.tick), fg, if y == y3 { 1.0 } else { 0.9 });
                        }
                    }
                } else {
                    let cy = h * 0.5;
                    let (cx_l, cx_r) = ((w as f64) * 0.25, (w as f64) * 0.75);
                    let base_r = 0.0; //(h * 0.14).min((w as f64) * 0.06);
                    let max_spike = h * 0.5;
                    let n = w.max(1);

                    for i in 0..n {
                        let sym_i = (if i < n / 2 { i * 2 } else { (n - 1 - i) * 2 }).max(1);
                        let b_l = self.mus_bands.get(sym_i).copied().unwrap_or(0) as f64;
                        let b_r = self.mus_bands2.get(sym_i).copied().unwrap_or(0) as f64;
                        let prev_l = self.mus_rad_l[i].max(base_r);
                        let prev_r = self.mus_rad_r[i].max(base_r);
                        let curr_l = prev_l + ((base_r + (b_l / 100.0) * max_spike) - prev_l) * sm;
                        let curr_r = prev_r + ((base_r + (b_r / 100.0) * max_spike) - prev_r) * sm;
                        self.mus_rad_l[i] = curr_l;
                        self.mus_rad_r[i] = curr_r;
                        let ang_l = (i as f64 / n as f64) * PI * 2.0;
                        let ang_r = PI - (i as f64 / n as f64) * PI * 2.0;
                        let (xl, yl) = ((cx_l + ang_l.cos() * curr_l * 2.0).round() as isize, (cy + ang_l.sin() * curr_l).round() as isize);
                        if xl >= 0 && yl >= 0 && (xl as usize) < w && (yl as usize) < self.h {
                            let (ux, uy) = (xl as usize, yl as usize);
                            self.raindrops[ux] = uy as f64;
                            self.trail_set(ux, uy, Self::crandom(&self.range, ux, uy, self.tick), fg, (b_l as f32 / 45.0).max(1.0));
                        }
                        let (xr, yr) = ((cx_r + ang_r.cos() * curr_r * 2.0).round() as isize, (cy + ang_r.sin() * curr_r).round() as isize);
                        if xr >= 0 && yr >= 0 && (xr as usize) < w && (yr as usize) < self.h {
                            let (ux, uy) = (xr as usize, yr as usize);
                            self.raindrops2[ux] = uy as f64;
                            self.trail_set(ux, uy, Self::crandom(&self.range, ux, uy, self.tick), fg, (b_r as f32 / 45.0).max(1.0));
                        }
                    }
                }
            } else {
                if self.visible == 0 || self.visible == 2 {
                    let mut found: bool = false;
                    // update all raindrops
                    // impl of drawFallingCharacters form p5js
                    for i in 0..self.w {
                        // add velocity to position
                        self.raindrops[i] += self.speeds[i] * self.speed * tfactor;
                        self.raindrops2[i] += self.speeds2[i] * self.speed * tfactor;

                        if i > self.command.len() {
                            if self.raindrops[i] > (self.h + 2) as f64 {
                                if self.layer == 1 {
                                    // move back to start if its reached the bottom edge
                                    self.raindrops[i] = 0.0;
                                }
                                found = true;
                            }
                            if self.raindrops2[i] > (self.h + 2) as f64 {
                                if self.layer == 1 {
                                    // move back to start if its reached the bottom edge aaaaaaaaaaaa
                                    self.raindrops2[i] = 0.0;
                                }
                                found = true;
                            }
                        }

                        // drawing the raindrops
                        if self.raindrops[i] >= 0.0 {
                            found = true;
                            let ch1 = Self::crandom(&self.range, i, self.raindrops[i] as usize, self.tick);
                            self.trail_set(i, self.raindrops[i] as usize, ch1, fg, 1.0);
                        }
                        if self.raindrops2[i] >= 0.0 {
                            found = true;
                            let ch1 = Self::crandom(&self.range, i, self.raindrops2[i] as usize, self.tick);
                            self.trail_set(i, self.raindrops2[i] as usize, ch1, fg, 1.0);
                        }
                    }
                    if !found && self.layer == 2 { 
                        if self.visible == 0 { self.visible = 1; } 
                        else { self.visible = 3; }
                    } // when all of the raindrops are out, stop rendering them
                }
            }

            if self.visible < 2 {
                // propagate the characters of the typed command
                // ok this borrowing is wild stuff
                for k in 0..self.char_prog.len() { // foreach propagator
                    let fc = &mut self.char_prog[k];
                    let (x, ch, max_row) = (fc.x, fc.ch, (fc.y as usize).min(self.h));
                    fc.y += 0.5 * tfactor;
                    let ypos: usize = fc.y as usize;
                    for row in 0..max_row { // for each y
                        self.trail_set(x, row, ch, fg, 1.0 - 0.5 * (row as f32) / (self.h as f32));
                    }
                    if ypos < self.h {
                        for j in (x + 1)..self.w { // for each x
                            if self.trails[(ypos) * self.w + j].brightness < 0.5 {
                                self.trail_set(j, ypos, ch, fg, 0.5);
                            }
                        }
                    }
                }
                if self.cursor_timer.elapsed() >= Duration::from_millis(500) {
                    self.cursor_visible = !self.cursor_visible;
                    self.cursor_timer = Instant::now();
                }
                let h: usize = self.h; let mut se: bool = false;
                self.outputs.retain_mut(|o| {
                    o.y += o.speed * tfactor;
                    if o.content == "Exiting Application." && o.y > self.h as f64 { se = true; }
                    o.y < (h as f64) 
                });
                if se { self.exit = true; }

                for idx in 0..self.outputs.len() {
                    let list: Vec<char> = self.outputs[idx].content.chars().collect();
                    // centering
                    let y = self.outputs[idx].y as usize;
                    if y >= self.h { continue; }
                    let mx = self.w / 2;
                    let w = list.len() / 2;
                    for (i, &c) in list.iter().enumerate() {
                        let x = (mx + i).saturating_sub(w);
                        self.trail_set(x, y, c, fg, 1.0);
                    }
                }
                if self.outputs.len() == 0 && self.layer == 2 {
                    if self.visible == 0 { self.visible = 2; }
                    else { self.visible = 3; } // if the outputs are out of screen, hide them
                    self.cursor_visible = false;
                }
            }
        }
        if self.layer == 2 {
            if self.playing {
                // spawning
                if self.spawn_timer <= 0.0 {
                    let x = fastrand::usize(..self.w);
                    let ch = if self.playrange.is_empty() { ' ' } else { self.playrange[fastrand::usize(..self.playrange.len())] };
                    let speed = self.drop_vel * (0.6 + fastrand::f64() * 0.4);
                    let kind = if fastrand::f64() > 0.98 { 1 } else { 0 }; // 1 = cyan shield repair
                    self.drops.push(Drop { x, y: 0.0, ch, speed, kind });
                    self.spawn_timer = self.spawn_delay;
                    if self.drop_vel < self.max_speed { self.drop_vel += self.g_rs; }
                    if self.spawn_delay > self.min_delay { self.spawn_delay -= self.g_rd; }
                } else {
                    self.spawn_timer -= tfactor;
                }

                // movement and collision with screen's bottom edge
                let bottom = self.h.saturating_sub(1) as f64;
                let mut hit_shield = false;
                let mut lost = false;
                let mut i = self.drops.len();
                while i > 0 {
                    i -= 1;
                    self.drops[i].y += self.drops[i].speed * tfactor;
                    if self.drops[i].y >= bottom {
                        let dx = self.drops[i].x.min(self.w - 1);
                        if self.shields.get(dx).copied().unwrap_or(0.0) > 0.0 {
                            self.spawn_explosion(dx as f64, bottom, 50, Color::Rgb(255, 0, 0));
                            for col in 0..self.w {
                                let dist = (dx as f64 - col as f64).abs() + 0.001;
                                self.shields[col] -= (255.0 / dist) * 2.0;
                            }
                            self.drops.remove(i);
                            hit_shield = true;
                        } else if self.drops[i].y > (self.h + 2) as f64 {
                            self.spawn_explosion(dx as f64, bottom, 80, Color::Rgb(255, 0, 0));
                            lost = true;
                            break;
                        }
                    }
                    let col = if self.drops[i].kind == 1 {
                        Color::Rgb(9, 255, 255)
                    } else if self.drops[i].kind == 2 {
                        Color::Rgb(255, 130, 9)
                    } else {
                        fg
                    };
                    let b = if self.drops[i].kind == 2 {
                        2.2 + fastrand::f32() * 0.8
                    } else {
                        230.0 / 255.0
                    };
                    self.trail_set(self.drops[i].x as usize, self.drops[i].y as usize, self.drops[i].ch, col, b);
                }
                if hit_shield { print!("\x07"); let _ = io::stdout().flush(); }
                if lost {
                    self.lose();
                }
            }

            // explosion update loop (continues running even after self.playing becomes false)
            for expl in &mut self.explosions {
                let mut z: bool = false;
                for p in &mut expl.particles {
                    p.vx *= 0.9;
                    p.vy *= 0.9;
                    p.x += p.vx * tfactor;
                    p.y += p.vy * tfactor;
                    p.b -= 8.0 * tfactor;
                    if p.b >= 0.0 { z = true; }
                }
                if !z { expl.deletee = true; }
            }
            self.explosions.retain(|e| !e.deletee);

            // once all explosions have finished after losing, fade the matrix rain back in
            if !self.playing && self.explosions.is_empty() {
                self.layer = 1;
                self.visible = 0;
                self.raindrops.fill(0.0);
                self.raindrops2.fill(0.0);
            }
        }
    }

    // draw only forwards to the widget renderer
    // the p5js draw() takes place in update() here
    fn draw(&self, frame: &mut Frame) {
        // call the render widget function
        frame.render_widget(self, frame.area());
    }

    fn handle_event(&mut self, event: Event) -> io::Result<()> {
        // take events
        match event {
            Event::Key(KeyEvent { 
                code: KeyCode::Esc,
                kind: KeyEventKind::Press,
                ..
            }) => {
                // dont directly exit when playing
                if self.layer == 0 {
                    self.layer = 1;
                } else if self.layer == 2 {
                    self.lose();
                } else {
                    self.exit_pressed();
                }
            }
            Event::Key(KeyEvent {
                code: KeyCode::Char('c'),
                kind: KeyEventKind::Press,
                modifiers: KeyModifiers::CONTROL,
                ..
            }) => self.exit_pressed(),
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                self.key_pressed(key);
            },
            Event::Resize(w, h) => self.resize(w as usize, h as usize),
            _ => {}
        }
        Ok(())
    }

    fn exit_pressed(&mut self) {
        self.exit = true;
    }

    fn key_pressed(&mut self, key: KeyEvent) {
        if self.layer == 0 {
            if key.code == KeyCode::Enter {
                self.layer = 1;
            }
            return;
        }

        if self.layer == 2 {
            if !self.playing {
                return;
            }
            if let KeyCode::Char(c) = key.code {
                let target = c.to_ascii_lowercase();
                let mut f: bool = false;
                let mut i = self.drops.len();
                while i > 0 {
                    i -= 1;
                    if self.drops[i].ch.to_ascii_lowercase() == target {
                        f = true;
                        let d = self.drops.remove(i);
                        self.score += (d.speed * 50.0) as u64;
                        let col = if d.kind == 1 {
                            self.shields.fill(255.0);
                            Color::Rgb(9, 255, 255)
                        } else {
                            if d.kind == 2 { Color::Rgb(255, 130, 9) } else {
                                self.t2c(self.fg_color)
                            }
                        };
                        self.spawn_explosion(d.x as f64, d.y, 50, col);
                    }
                }
                if !f {
                    let x = fastrand::usize(..self.w);
                    let ch = if self.playrange.is_empty() { ' ' } else { self.playrange[fastrand::usize(..self.playrange.len())] };
                    let speed = 2.0 * self.drop_vel * (0.6 + fastrand::f64() * 0.4);
                    self.drops.push(Drop { x, y: 0.0, ch, speed, kind: 2 });
                }
            }
            return;
        }

        match key.code {
            KeyCode::Backspace => {
                if !self.command.is_empty() && self.cursor_pos > 0 {
                    self.cursor_pos -= 1; // decrement index
                    self.command.remove(self.cursor_pos); // remove at index
                    self.char_prog.retain_mut(|fc| {
                        if fc.x == self.cursor_pos { false } 
                        else { if fc.x > self.cursor_pos { fc.x -= 1; } true }
                    });
                }
            }
            KeyCode::Delete => {
                // delete keys to the right
                if self.cursor_pos < self.command.len() {
                    self.command.remove(self.cursor_pos);
                    self.char_prog.retain_mut(|fc| {
                        if fc.x == self.cursor_pos { false } 
                        else { if fc.x > self.cursor_pos { fc.x -= 1; } true }
                    });
                }
            }
            KeyCode::Left => {
                if self.cursor_pos > 0 {
                    self.cursor_pos -= 1;
                }
            }
            KeyCode::Right => {
                if self.cursor_pos < self.command.len() {
                    self.cursor_pos += 1;
                }
            }
            KeyCode::Up => {
                // lets say theres 3 commands in the vector
                // when rollback is 0:
                // roll back is less than 3, rollback++, load prev_commands[1 - 1]
                // when rollback is 2:
                // roll back is less than 3, rollback++, load prev_commands[3 - 1]
                // when rollback is 3: it is not less than 3 
                if self.rollback < self.prev_commands.len() {
                    self.rollback += 1;
                    self.command = self.prev_commands[self.rollback - 1].clone();
                    self.cursor_pos = self.command.len();
                }
            }
            KeyCode::Down => {
                if self.rollback > 1 {
                    // load future command relative to current rollback posision
                    self.rollback -= 1;
                    self.command = self.prev_commands[self.rollback - 1].clone();
                    self.cursor_pos = self.command.len();
                } else if self.rollback == 1 {
                    // clear out everything P:
                    self.rollback = 0;
                    self.command.clear();
                    self.char_prog.clear();
                    self.cursor_pos = 0;
                }
            }
            KeyCode::Enter => {
                if !self.command.is_empty() {
                    self.prev_commands.insert(0, self.command.clone());
                    let cmd: String = self.command.iter().collect(); // collect as string
                    // clear out command
                    self.command.clear();
                    self.char_prog.clear();
                    self.cursor_pos = 0;
                    self.rollback = 0;
                    self.handle_command(cmd);
                }
            }
            KeyCode::Char(c) => {
                if self.cursor_pos < self.command.len() {
                    self.command[self.cursor_pos] = c;
                } else {
                    self.command.insert(self.cursor_pos, c);
                }
                self.char_prog.push(PropChar { x: self.cursor_pos, y: 0.0, ch: c });
                self.cursor_pos += 1;
            }
            _ => {}
        }
    }

    fn handle_command(&mut self, cmd: String) {
        // command parsing
        let trimmed = cmd.trim();
        if trimmed.is_empty() { return; }
        let mut parts = trimmed.splitn(2, ' ');
        let command = parts.next().unwrap_or("").to_lowercase();
        let param = parts.next().unwrap_or("").trim();

        let output = match command.as_str() {
            "exit" => "Exiting Application.".to_string(),
            "play" => {
                self.score = 0;
                self.layer = 2;
                self.playing = true;
                self.explosions.clear();
                self.drops.clear();
                self.shields.fill(255.0);
                self.spawn_timer = 180.0;
                self.spawn_delay = 60.0;
                self.drop_vel = 0.1;
                "Type the falling characters.".to_string()
            }
            "score" => format!("Last score: {}", self.score),
            "speed" => match param.parse::<f64>() {
                Ok(spd) => {
                    self.speed = spd;
                    format!("Speed set to {}", spd)
                }
                Err(_) => "Specify a decimal number bro".to_string()
            }
            "setarr" => {
                if !param.is_empty() {
                    self.range = param.chars().collect();
                    "Character array changed.".to_string()
                } else {
                    "No parameter provided".to_string()
                }
            }
            "playchars" => {
                if !param.is_empty() {
                    self.playrange = param.chars().collect();
                    format!("Character array changed to: {}", param)
                } else {
                    "No parameter provided for playchars.".to_string()
                }
            }
            "reset" => {
                self.range = ALL_CHARS.chars().collect();
                self.playrange = PLAY_CHARS.chars().collect();
                "Character array reset".to_string()
            }
            "clear" => {
                self.raindrops.fill(-50.0);
                self.raindrops2.fill(-50.0);
                "".to_string()
            }
            "color" => match Self::parse_rgb(param) {
                Some(col) => {
                    self.fg_color = col;
                    "Color changed".to_string()
                }
                None => "Invalid color format. Use 'color R, G, B'.".to_string()
            }
            "bg" => match Self::parse_rgb(param) {
                Some(col) => {
                    self.bg_color = col;
                    "Background color changed".to_string()
                }
                None => "Invalid color format. Use 'color R, G, B'.".to_string()
            }
            "fade" => match param.parse::<u8>() {
                Ok(o) => {
                    self.fade_rate = (o as f32 / 255.0).max(0.01);
                    "Fade rate changed.".to_string()
                }
                Err(_) => "Invalid fade (enter value 0-255)".to_string()
            }
            "music" => match self.play_music(param) {
                Ok(()) => {
                    format!("Playing {}", param.to_string())
                }
                Err(_) => "Failed to load music file".to_string()
            }
            "pause" => {
                self.music(false);
                "Paused".to_string()
            }
            "continue" => {
                self.music(true);
                "".to_string()
            }
            "mode" => {
                self.mus_mode = !self.mus_mode;
                "".to_string()
            }
            "vol" => match param.parse::<u8>() {
                Ok(i) => {
                    if i <= 100 {
                        self.vol(i);
                        "".to_string()
                    } else {
                        "Enter a number between 0 and 100".to_string()
                    }
                }
                Err(_) => "Enter a valid number".to_string()
            }
            _ => format!("Unknown command: {}", command)
        };
        let speed = if output == "Type the falling characters." { 0.1 } else { 0.5 };
        self.outputs.push(
            Output { content: output, y: 0.0, speed }
        );
    }

    // update width and height on resize
    fn resize(&mut self, w: usize, h: usize) {
        // prevent zero-size by using max(1)
        let _w = self.w; let _h = self.h;
        self.w = w.max(1);
        self.h = h.max(1);
        // initiate the raindrop arrays
        self.raindrops.resize_with(self.w, || -(fastrand::f64() * (self.h as f64 * 1.0)));
        self.raindrops2.resize_with(self.w, || -(fastrand::f64() * (self.h as f64 * 1.0)));
        // random speeds, ranged 0.5 to 1
        self.speeds.resize_with(self.w, || self.sdev + fastrand::f64() * (1.0 - self.sdev));
        self.speeds2.resize_with(self.w, || self.sdev + fastrand::f64() * (1.0 - self.sdev));
        self.shields.resize(self.w, 255.0);
        self.intro_drops.resize(self.w, 0.0);
        self.mus_bands.resize(self.w, 0);
        self.mus_rad_l.resize(self.w, 0.0);
        self.mus_rad_r.resize(self.w, 0.0);
        // trail migration
        let mut _trails = vec![
            TrailCell { ch: ' ', brightness: 0.0, color: Color::Rgb(0, 0, 0) }; 
            self.w * self.h];

        if !self.trails.is_empty() {
            for y in 0.._h.min(self.h) {
                for x in 0.._w.min(self.w) {
                    _trails[y * self.w + x] = self.trails[y * _w + x];
                }
            }
        }
        self.trails = _trails;
    }
}

// implementation of the widget renderer
impl Widget for &Game {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let bg = self.t2c(self.bg_color);
        let fg = self.t2c(self.fg_color);
        const BOLD: Style = Style::new().add_modifier(Modifier::BOLD);
        buf.set_style(area, Style::default().bg(bg));

        // draw the matrixx
        for (y, row) in self.trails.chunks_exact(self.w).take(area.height as usize).enumerate() {
            for (x, &t) in row.iter().take(area.width as usize).enumerate() {
                // prevents crash in case of non-ascii
                if !t.ch.is_ascii() && (x + 1 == self.w) { continue; }
                // ok so while the thing is inside the screen
                let cell = &mut buf[(x as u16, y as u16)];
                // if brightness is 1, draw a bold white character
                if t.brightness >= 1.0 && t.ch != ' ' {
                    let head_col = if t.brightness >= 1.0 { Color::White } else { t.color };
                    cell.set_char(t.ch).set_style(Style::reset().fg(head_col).bg(bg).add_modifier(Modifier::BOLD));
                } else if t.brightness > 0.05 && t.ch != ' ' {
                    // otherwise draw a dimmed character
                    let step = (t.brightness.clamp(0.0, 1.0) * 12.0).round() as u16;
                    let dimmed = self.dim_color(t.color, step);
                    cell.set_char(t.ch).set_style(Style::reset().fg(dimmed).bg(bg));
                } else {
                    // or if trailcell is brightness zero or empty, draw nothin
                    cell.set_char(' ').set_style(Style::reset().bg(bg));
                }
            }
        }

        if self.layer == 2 {
            for expl in &self.explosions {
                for p in &expl.particles {
                    let (x, y) = (p.x.round() as i32, p.y.round() as i32);
                    if x >= 0 && y >= 0 && (x as u16) < area.width && (y as u16) < area.height {
                        let idx = ((x + y).unsigned_abs() as usize) % self.range.len().max(1);
                        let ch = self.range.get(idx).copied().unwrap_or('*');
                        let bge = if p.b > 230.0 { fg } else { bg };
                        buf[(x as u16, y as u16)].set_char(ch).set_fg(self.dim_color(expl.color, (p.b.clamp(0.0, 255.0) * 12.0 / 255.0).round() as u16)).set_bg(bge);
                    }
                }
            }

            for d in &self.drops {
                let (x, y) = (d.x as u16, d.y as u16);
                if x < area.width && y < area.height {
                    let col = if d.kind == 1 { Color::Rgb(9, 255, 255) } else { if d.kind == 2 { Color::White } else { fg } };
                    buf[(x, y)].set_char(d.ch).set_fg(col).set_style(BOLD);
                }
            }

            let bottom_y = area.height.saturating_sub(1);
            for x in 0..area.width as usize {
                if let Some(&hp) = self.shields.get(x) {
                    let step = ((hp.clamp(0.0, 255.0) / 255.0) * 12.0).round() as u16;
                    if step > 0 {
                        buf[(x as u16, bottom_y)].set_char('█').set_fg(self.dim_color(fg, step));
                    }
                }
            }
            let score_str = format!(" Score: {} ", self.lscore);
            buf.set_string(0, bottom_y - 1, &score_str, Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD));
        } else if self.layer == 1 {
            // draw typed commands, cursor and outputs
            let mut col: u16 = 0;
            for &ch in &self.command {
                let w = if ch.is_ascii() { 1 } else { 2 };
                if col + w > area.width {
                    break;
                }
                buf[(col, 0)]
                    .set_char(ch)
                    .set_fg(fg)
                    .set_style(BOLD);
                col += w;
            }
            if self.cursor_visible && (self.cursor_pos as u16) < area.width {
                buf[(self.cursor_pos as u16, 0)]
                    .set_fg(bg)
                    .set_bg(fg);
            }
        }

        for o in &self.outputs {
            let list: Vec<char> = o.content.chars().collect();
            // centering
            let y = o.y as u16;
            if y >= area.height { continue; }
            let mx = (self.w / 2) as u16;
            let w = (list.len() / 2) as u16;
            for (i, &c) in list.iter().enumerate() {
                let x = (mx + (i as u16)).saturating_sub(w);
                if x + 1 < area.width {
                    buf[(x, y)].set_char(c).set_fg(Color::White).set_bg(bg).set_style(BOLD);
                }
            }
        }
    }
}

// AudioTap constructor
impl<S> AudioTap<S> where S: Source<Item = f32> {
    fn new(decoder: S, samples: Arc<Mutex<(VecDeque<f32>, VecDeque<f32>)>>) -> Self {
        let channels = decoder.channels().get();
        Self { decoder, samples, channels, i_channel: 0, acc: 0.0 }
    }
}

// code of the audiotap
impl<S> Iterator for AudioTap<S> where S: Source<Item = f32> {
    type Item = f32;
    fn next(&mut self) -> Option<Self::Item> {
        let raw = self.decoder.next()?;
        if self.channels == 1 {
            if let Ok(mut buf) = self.samples.try_lock() {
                if buf.0.len() >= 2048 { buf.0.pop_front(); buf.1.pop_front(); }
                buf.0.push_back(raw);
                buf.1.push_back(raw);
            }
        } else {
            if self.i_channel == 0 {
                self.acc = raw;
            } else if self.i_channel == 1 {
                if let Ok(mut buf) = self.samples.try_lock() {
                    if buf.0.len() >= 2048 { buf.0.pop_front(); buf.1.pop_front(); }
                    buf.0.push_back(self.acc);
                    buf.1.push_back(raw);
                }
            }
            self.i_channel = (self.i_channel + 1) % self.channels;
        }
        Some(raw)
    }
}

// rodio wrappers for forwardign stream metadata
impl<S> Source for AudioTap<S> where S: Source<Item = f32> {
    fn current_span_len(&self) -> Option<usize> { self.decoder.current_span_len() }
    fn channels(&self) -> rodio::ChannelCount { self.decoder.channels() }
    fn sample_rate(&self) -> rodio::SampleRate { self.decoder.sample_rate() }
    fn total_duration(&self) -> Option<Duration> { self.decoder.total_duration() }
}

// prevent standard error output
fn silence_stderr() {
    #[cfg(unix)]
    if let Ok(f) = std::fs::OpenOptions::new().write(true).open("/dev/null") {
        extern "C" { fn dup2(old: i32, new: i32) -> i32; }
        unsafe { dup2(std::os::unix::io::AsRawFd::as_raw_fd(&f), 2); }
    }
    #[cfg(windows)]
    if let Ok(f) = std::fs::OpenOptions::new().write(true).open("NUL") {
        extern "system" { fn SetStdHandle(id: u32, h: *mut std::ffi::c_void) -> i32; }
        unsafe { SetStdHandle(0xFFFF_FFF4, std::os::windows::io::AsRawHandle::as_raw_handle(&f)); }
        std::mem::forget(f);
    }
}

fn main() -> io::Result<()> {
    silence_stderr();
    ratatui::run(|terminal| {
        let size = terminal.size()?;
        let mut game = Game::new(size.width as usize, size.height as usize);
        game.run(terminal)
    })
}
