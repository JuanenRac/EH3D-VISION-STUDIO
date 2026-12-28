// =============================================================================
// EH3D-VISION-STUDIO - tests/progressive.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The progressive kind of JPEG: pictures coded by a small coder of the test, in the scans a usual coder writes (first bits and refinements, runs of blocks with nothing left, restart
//! intervals, one component or three), are read back exactly as the same coefficients are when they come in one scan; a picture with a part missing, a scan out of order, too many
//! scans or a cut is an error and never a panic.

use eh3d_vision_studio::image::Gray;
use eh3d_vision_studio::mjpeg::{
    code_of, decode, JpegSettings, BAD_DATA, CODES, MAX_SCANS, TRUNCATED,
};

const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

#[derive(Default)]
struct Writer {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Writer {
    fn bits(&mut self, value: u32, count: u32) {
        for i in (0..count).rev() {
            self.acc = (self.acc << 1) | ((value >> i) & 1);
            self.n += 1;
            if self.n == 8 {
                let b = self.acc as u8;
                self.out.push(b);
                if b == 0xFF {
                    self.out.push(0);
                }
                self.acc = 0;
                self.n = 0;
            }
        }
    }

    fn flush(&mut self) {
        while self.n != 0 {
            self.bits(1, 1);
        }
    }

    /// The symbol `run`/`size` of the table of the coefficients, whose codes are all of 8 bits.
    fn ac(&mut self, run: u32, size: u32) {
        self.bits(run * 11 + size, 8);
    }

    /// The run of blocks that are left as they are.
    fn end_of_blocks(&mut self, count: &mut u32) {
        if *count > 0 {
            let r = 31 - count.leading_zeros();
            self.ac(r, 0);
            self.bits(*count - (1 << r), r);
            *count = 0;
        }
    }
}

fn marker(out: &mut Vec<u8>, m: u8, body: &[u8]) {
    out.extend_from_slice(&[0xFF, m]);
    out.extend_from_slice(&((body.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(body);
}

/// The quantised coefficients of the block (bx, by), in the zigzag order; the step is 1.
fn coefficients(g: &Gray, bx: usize, by: usize) -> [i32; 64] {
    let mut f = [0i32; 64];
    for (k, out) in f.iter_mut().enumerate() {
        let (u, v) = (ZIGZAG[k] % 8, ZIGZAG[k] / 8);
        let c = |i: usize| {
            if i == 0 {
                std::f64::consts::FRAC_1_SQRT_2
            } else {
                1.0
            }
        };
        let mut sum = 0.0;
        for y in 0..8 {
            for x in 0..8 {
                let (px, py) = ((bx * 8 + x).min(g.w - 1), (by * 8 + y).min(g.h - 1));
                sum += (f64::from(g.data[py * g.w + px]) - 128.0)
                    * ((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI / 16.0).cos()
                    * ((2 * y + 1) as f64 * v as f64 * std::f64::consts::PI / 16.0).cos();
            }
        }
        *out = (0.25 * c(u) * c(v) * sum).round() as i32;
    }
    f
}

fn category(v: i32) -> u32 {
    32 - v.unsigned_abs().leading_zeros()
}

fn put_value(w: &mut Writer, v: i32) {
    let cat = category(v);
    if cat > 0 {
        let raw = if v > 0 { v } else { v - 1 };
        w.bits((raw as u32) & ((1 << cat) - 1), cat);
    }
}

/// A scan: the components (0 is the brightness), the part of the zigzag order and the bits.
#[derive(Clone)]
struct Scan {
    comps: Vec<usize>,
    ss: usize,
    se: usize,
    ah: u8,
    al: u8,
}

fn scan(comps: &[usize], ss: usize, se: usize, ah: u8, al: u8) -> Scan {
    Scan {
        comps: comps.to_vec(),
        ss,
        se,
        ah,
        al,
    }
}

/// The usual scans, the colour in the ones of the first coefficient and in one of its own.
fn usual(colour: bool) -> Vec<Scan> {
    let all: &[usize] = if colour { &[0, 1, 2] } else { &[0] };
    let mut v = vec![scan(all, 0, 0, 0, 1), scan(&[0], 1, 5, 0, 2)];
    if colour {
        v.push(scan(&[1], 1, 63, 0, 0));
    }
    v.extend([
        scan(&[0], 6, 63, 0, 1),
        scan(&[0], 1, 5, 2, 1),
        scan(all, 0, 0, 1, 0),
        scan(&[0], 1, 5, 1, 0),
        scan(&[0], 6, 63, 1, 0),
    ]);
    v
}

fn write_scan(out: &mut Vec<u8>, g: &Gray, colour: bool, restart: usize, s: &Scan) {
    let mut sos = vec![s.comps.len() as u8];
    for &c in &s.comps {
        sos.extend_from_slice(&[c as u8 + 1, 0]);
    }
    sos.extend_from_slice(&[s.ss as u8, s.se as u8, s.ah << 4 | s.al]);
    marker(out, 0xDA, &sos);
    let unit = if colour { 16 } else { 8 };
    let interleaved = s.comps.len() > 1;
    let (grid_x, grid_y) = if interleaved || !colour {
        (g.w.div_ceil(unit), g.h.div_ceil(unit))
    } else if s.comps[0] == 0 {
        (g.w.div_ceil(8), g.h.div_ceil(8))
    } else {
        (g.w.div_ceil(16), g.h.div_ceil(16))
    };
    let mut w = Writer::default();
    let mut preds = [0i32; 3];
    let mut ends = 0u32;
    for n in 0..grid_x * grid_y {
        if restart > 0 && n > 0 && n % restart == 0 {
            w.end_of_blocks(&mut ends);
            w.flush();
            w.out
                .extend_from_slice(&[0xFF, 0xD0 + ((n / restart - 1) % 8) as u8]);
            preds = [0; 3];
        }
        let (mx, my) = (n % grid_x, n / grid_x);
        for &c in &s.comps {
            let places: &[(usize, usize)] = if interleaved && colour && c == 0 {
                &[(0, 0), (1, 0), (0, 1), (1, 1)]
            } else {
                &[(0, 0)]
            };
            for &(dx, dy) in places {
                let f = if c != 0 {
                    [0i32; 64]
                } else if interleaved && colour {
                    coefficients(g, mx * 2 + dx, my * 2 + dy)
                } else {
                    coefficients(g, mx, my)
                };
                if s.ss == 0 && s.ah == 0 {
                    let v = f[0] >> s.al;
                    let diff = v - preds[c];
                    preds[c] = v;
                    w.bits(category(diff), 4);
                    put_value(&mut w, diff);
                } else if s.ss == 0 {
                    w.bits(((f[0] >> s.al) & 1) as u32, 1);
                } else if s.ah == 0 {
                    let mut zeros = 0u32;
                    for &value in &f[s.ss..=s.se] {
                        let v = value.signum() * (value.abs() >> s.al);
                        if v == 0 {
                            zeros += 1;
                            continue;
                        }
                        w.end_of_blocks(&mut ends);
                        while zeros > 15 {
                            w.ac(15, 0);
                            zeros -= 16;
                        }
                        w.ac(zeros, category(v));
                        put_value(&mut w, v);
                        zeros = 0;
                    }
                    if zeros > 0 {
                        ends += 1;
                    }
                } else {
                    refine_block(&mut w, &f, s);
                }
            }
        }
    }
    w.end_of_blocks(&mut ends);
    w.flush();
    out.extend_from_slice(&w.out);
}

fn refine_block(w: &mut Writer, f: &[i32; 64], s: &Scan) {
    let magnitude = |k: usize| f[k].abs() >> s.al;
    let last_new = (s.ss..=s.se).rev().find(|&k| magnitude(k) == 1);
    let mut zeros = 0u32;
    let mut corrections: Vec<u32> = Vec::new();
    let send = |w: &mut Writer, c: &mut Vec<u32>| {
        for bit in c.drain(..) {
            w.bits(bit, 1);
        }
    };
    for (k, &value) in f.iter().enumerate().take(s.se + 1).skip(s.ss) {
        let m = magnitude(k);
        if m > 1 {
            corrections.push((m & 1) as u32);
        } else if m == 1 {
            w.ac(zeros, 1);
            w.bits(u32::from(value > 0), 1);
            send(w, &mut corrections);
            zeros = 0;
        } else {
            zeros += 1;
            if zeros == 16 && last_new.is_some_and(|l| l > k) {
                w.ac(15, 0);
                send(w, &mut corrections);
                zeros = 0;
            }
        }
    }
    if zeros > 0 || !corrections.is_empty() {
        w.ac(0, 0);
        send(w, &mut corrections);
    }
}

fn encode(g: &Gray, colour: bool, restart: usize, scans: &[Scan]) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8];
    marker(&mut out, 0xDB, &[&[0u8][..], &[1u8; 64][..]].concat());
    let mut dc = vec![0x00u8];
    let mut counts = [0u8; 16];
    counts[3] = 12;
    dc.extend_from_slice(&counts);
    dc.extend(0..12u8);
    marker(&mut out, 0xC4, &dc);
    let mut ac = vec![0x10u8];
    let mut counts = [0u8; 16];
    counts[7] = 176;
    ac.extend_from_slice(&counts);
    for run in 0..16u8 {
        for size in 0..=10u8 {
            ac.push(run << 4 | size);
        }
    }
    marker(&mut out, 0xC4, &ac);
    if restart > 0 {
        marker(&mut out, 0xDD, &(restart as u16).to_be_bytes());
    }
    let mut sof = vec![8u8];
    sof.extend_from_slice(&(g.h as u16).to_be_bytes());
    sof.extend_from_slice(&(g.w as u16).to_be_bytes());
    if colour {
        sof.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 0, 3, 0x11, 0]);
    } else {
        sof.extend_from_slice(&[1, 1, 0x11, 0]);
    }
    marker(&mut out, 0xC2, &sof);
    for s in scans {
        write_scan(&mut out, g, colour, restart, s);
    }
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
}

/// A slope with a soft bump and a square, so that there are coefficients of every size.
fn picture(w: usize, h: usize) -> Gray {
    let data: Vec<u8> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let square = if (5..19).contains(&x) && (3..12).contains(&y) {
                90
            } else {
                0
            };
            (40 + x * 2 + y + square).min(255) as u8
        })
        .collect();
    Gray::new(w, h, data).unwrap()
}

/// The same picture with every coefficient in one scan of each part, at once.
fn whole(colour: bool) -> Vec<Scan> {
    let all: &[usize] = if colour { &[0, 1, 2] } else { &[0] };
    vec![scan(all, 0, 0, 0, 0), scan(&[0], 1, 63, 0, 0)]
}

fn read(bytes: &[u8]) -> Result<Gray, String> {
    decode(bytes, &JpegSettings::default())
}

#[test]
fn a_progressive_picture_is_read_as_the_picture_it_codes() {
    for (w, h) in [(8, 8), (37, 21), (64, 48), (1, 1)] {
        let g = picture(w, h);
        for colour in [false, true] {
            for restart in [0, 3] {
                let got = read(&encode(&g, colour, restart, &usual(colour))).unwrap();
                let once = read(&encode(&g, colour, restart, &whole(colour))).unwrap();
                assert_eq!(got.data, once.data, "{w} {h} {colour} {restart}");
                assert!(got
                    .data
                    .iter()
                    .zip(&g.data)
                    .all(|(&a, &b)| (i32::from(a) - i32::from(b)).abs() <= 2));
            }
        }
    }
}

#[test]
fn a_part_that_never_arrives_and_a_scan_out_of_order_are_refused() {
    let g = picture(24, 16);
    let mut scans = usual(false);
    scans.pop();
    assert!(read(&encode(&g, false, 0, &scans))
        .unwrap_err()
        .starts_with(TRUNCATED));
    for bad in [
        vec![scan(&[0], 0, 0, 1, 0)],
        vec![scan(&[0], 0, 0, 0, 0), scan(&[0], 0, 0, 0, 0)],
        vec![scan(&[0], 0, 5, 0, 0)],
        vec![scan(&[0], 0, 0, 0, 2), scan(&[0], 0, 0, 2, 0)],
    ] {
        let e = read(&encode(&g, false, 0, &bad)).unwrap_err();
        assert!(e.starts_with(BAD_DATA), "{e}");
    }
    let mut many = whole(true);
    many.extend(std::iter::repeat_n(scan(&[1], 1, 63, 0, 0), MAX_SCANS));
    assert!(read(&encode(&g, true, 0, &many))
        .unwrap_err()
        .starts_with(BAD_DATA));
}

#[test]
fn a_progressive_picture_that_is_cut_or_changed_never_panics() {
    let good = encode(&picture(24, 16), true, 2, &usual(true));
    for cut in 0..good.len() {
        let e = read(&good[..cut]).unwrap_err();
        assert!(CODES.contains(&code_of(&e)), "{cut}: {e}");
    }
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    for _ in 0..4000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut bytes = good.clone();
        let at = (seed % bytes.len() as u64) as usize;
        bytes[at] = (seed >> 32) as u8;
        if let Err(e) = read(&bytes) {
            assert!(CODES.contains(&code_of(&e)), "{e}");
        }
    }
}
