//! The windowed mode (petri-design §6.2, §7.2, §8.2). The window's checks of start-up step 2 run
//! in process with synthetic capabilities and surface formats; the window itself runs as an X11
//! client of a private `Xvfb`, where XTest presses its mouse buttons and keys, and the test reads
//! the result from the run directory and the exit status. A window test is reported
//! `unavailable` and skipped when `Xvfb`, `python3`, `libXtst`, XTEST or a Vulkan adapter able to
//! present to the window is missing.
mod common;
mod x11;
use common::scratch;
use nanocrick::abi::status;
use nanocrick::WireRecord;
use nc_petri::cli::{startup, Flags};
use nc_petri::command::CMD_SEED;
use nc_petri::controls::cursor_to_cell;
use nc_petri::prng::{byte, SplitMix64};
use nc_petri::render::gpu::Caps;
use nc_petri::render::window::{pick_format, window_check};
use std::fs::File;
use std::path::{Path, PathBuf};
use wgpu::TextureFormat as F;
use x11::{wait_until, Display, Running, Win};

const BIN: &str = env!("CARGO_BIN_EXE_nc-petri");

fn flags(args: &[&str]) -> Flags {
    nc_petri::cli::parse_flags(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
}

// @spec NC-ZOO-PETRI-VIEW-029
#[test]
fn the_surface_format_is_a_non_srgb_8_bit_format_or_none() {
    assert_eq!(pick_format(&[F::Bgra8UnormSrgb, F::Bgra8Unorm, F::Rgba8Unorm]), Some(F::Bgra8Unorm));
    assert_eq!(pick_format(&[F::Rgba16Float, F::Rgba8UnormSrgb, F::Rgba8Unorm]), Some(F::Rgba8Unorm));
    assert_eq!(pick_format(&[F::Bgra8UnormSrgb, F::Rgb10a2Unorm, F::Rgba16Float]), None);
    assert_eq!(pick_format(&[]), None);
}

// @spec NC-ZOO-PETRI-VIEW-010, NC-ZOO-PETRI-VIEW-029
#[test]
fn the_window_checks_exit_69_naming_what_is_missing_after_the_usage_checks_and_before_any_file() {
    let sc = 3072u64; // 64 × 36
    let good = Caps { compute_shaders: true, fragment_storage: true, max_storage_buffers_per_shader_stage: 8, max_storage_buffer_binding_size: sc * 64, max_buffer_size: sc * 64 };
    let srgb_only = [F::Bgra8UnormSrgb, F::Rgba8UnormSrgb, F::Rgba16Float];
    let ok_formats = [F::Bgra8UnormSrgb, F::Bgra8Unorm];
    assert_eq!(window_check(&good, &ok_formats, sc), Ok(F::Bgra8Unorm));

    let d = scratch("win-check").join("run");
    let size = ["--dir", d.to_str().unwrap(), "--size", "64x36"];
    let mut called = false;
    // A step-2 usage failure (no monitor and no --size) exits 64 before the window checks.
    let e = startup(&flags(&["--dir", d.to_str().unwrap()]), None, &mut |sc| {
        called = true;
        window_check(&good, &srgb_only, sc).map(|_| ())
    })
    .unwrap_err();
    assert_eq!(e.0, 64, "{e:?}");
    assert!(!called, "the window checks come after the usage checks");
    // No non-Srgb 8-bit surface format: 69 naming the surface formats, nothing created.
    let e = startup(&flags(&size), None, &mut |sc| window_check(&good, &srgb_only, sc).map(|_| ())).unwrap_err();
    assert_eq!(e.0, 69, "{e:?}");
    assert!(e.1.contains("surface") && e.1.contains("Bgra8UnormSrgb"), "names the surface formats: {}", e.1);
    assert!(!d.exists(), "no file is created");
    // Each missing capability or limit: 69 naming it.
    let lacking = [
        (Caps { compute_shaders: false, ..good }, "COMPUTE_SHADERS"),
        (Caps { fragment_storage: false, ..good }, "FRAGMENT_STORAGE"),
        (Caps { max_storage_buffers_per_shader_stage: 1, ..good }, "max_storage_buffers_per_shader_stage"),
        (Caps { max_storage_buffer_binding_size: sc * 64 - 1, ..good }, "max_storage_buffer_binding_size"),
        (Caps { max_buffer_size: sc * 64 - 1, ..good }, "max_buffer_size"),
    ];
    for (caps, name) in lacking {
        let e = startup(&flags(&size), None, &mut |sc| window_check(&caps, &ok_formats, sc).map(|_| ())).unwrap_err();
        assert!(e.0 == 69 && e.1.contains(name), "{name}: {e:?}");
        assert!(!d.exists(), "{name}: no file is created");
    }
    // Over an existing run, --fresh deletes nothing when a window check fails.
    std::fs::create_dir_all(&d).unwrap();
    let z = startup(&flags(&size), None, &mut |_| Ok(())).unwrap();
    std::fs::write(z.dir.join("ingress.bin"), [0u8; 128]).unwrap();
    let before: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
    let fresh = ["--dir", d.to_str().unwrap(), "--size", "64x36", "--fresh"];
    let e = startup(&flags(&fresh), None, &mut |sc| window_check(&good, &srgb_only, sc).map(|_| ())).unwrap_err();
    assert_eq!(e.0, 69);
    let after: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(before, after, "the run files are untouched");
}

// ---- The window as an X11 client of a private Xvfb ------------------------------------------

fn log(dir: &Path) -> Vec<WireRecord> {
    if !dir.join("ingress.bin").exists() {
        return Vec::new();
    }
    bytemuck::pod_collect_to_vec(&std::fs::read(dir.join("ingress.bin")).unwrap())
}

fn stderr_of(dir: &Path) -> String {
    std::fs::read_to_string(dir.with_extension("stderr")).unwrap_or_default()
}

fn display() -> Option<Display> {
    match Display::start() {
        Ok(x) => Some(x),
        Err(why) => {
            eprintln!("window test unavailable: {why}");
            None
        }
    }
}

fn spawn(x: &Display, dir: &Path, args: &[&str]) -> Running {
    let err = File::create(dir.with_extension("stderr")).unwrap();
    Running(x.command(BIN).args(["--fresh", "--dir", dir.to_str().unwrap()]).args(args).stderr(err).spawn().unwrap())
}

/// A fresh windowed run of a `64 × 36` dish in a new directory, its window found and its first
/// ticks run; `Err` is the reason the test is unavailable.
fn open(x: &Display, name: &str) -> Result<(PathBuf, Running, Win), String> {
    let dir = scratch(name).join("run");
    let mut run = spawn(x, &dir, &["--size", "64x36", "--seed", "7"]);
    let win = x.find("nc-petri", 20);
    if run.exited() {
        return Err(format!("nc-petri exited before its window was usable: {}", stderr_of(&dir)));
    }
    let win = win.map_err(|e| format!("{e}; nc-petri: {}", stderr_of(&dir)))?;
    if !wait_until(20, || log(&dir).iter().filter(|r| r.status_flag == status::TICK).count() >= 4) {
        return Err(format!("no ticks within 20 s: {}", stderr_of(&dir)));
    }
    Ok((dir, run, win))
}

// @spec NC-ZOO-PETRI-CLI-014
#[test]
fn a_left_click_queues_a_seed_for_the_cell_under_the_pointer_from_the_viewer_stream() {
    let Some(x) = display() else { return };
    let (dir, mut run, win) = match open(&x, "win-seed") {
        Ok(o) => o,
        Err(why) => {
            eprintln!("window test unavailable: {why}");
            return;
        }
    };
    let clicks = [(win.w as i32 / 3, win.h as i32 / 4), (win.w as i32 - 1, win.h as i32 - 1)];
    x.click(&win, clicks[0].0, clicks[0].1, 1);
    x.click(&win, win.w as i32 / 2, win.h as i32 / 2, 3); // the right button seeds nothing
    x.click(&win, clicks[1].0, clicks[1].1, 1);
    assert!(wait_until(10, || log(&dir).iter().filter(|r| r.category_code == CMD_SEED && r.status_flag == status::NORMAL).count() >= 2), "two seeds logged: {}", stderr_of(&dir));
    x.key(&win, "Escape");
    assert_eq!(run.wait(20).and_then(|s| s.code()), Some(0), "{}", stderr_of(&dir));

    let seeds: Vec<WireRecord> = log(&dir).into_iter().filter(|r| r.status_flag == status::NORMAL).collect();
    assert_eq!(seeds.len(), 2, "one SEED per left press, none for the right button");
    let mut viewer = SplitMix64(!7u64);
    for (r, &(cx, cy)) in seeds.iter().zip(&clicks) {
        let (cx, cy) = (f64::from(cx), f64::from(cy));
        let (cell_x, cell_y) = cursor_to_cell(cx, cy, win.w, win.h, 64, 36).expect("on the surface");
        let (o1, o2, o3) = (viewer.next(), viewer.next(), viewer.next());
        assert_eq!(r.category_code, CMD_SEED);
        assert_eq!(r.domain_id, cell_y * 64 + cell_x, "the cell cursor_to_cell gives");
        assert_eq!(r.payload[0..8], std::array::from_fn::<u8, 8, _>(|k| byte(o1, k)), "genome from output 1");
        assert_eq!(r.payload[8..11], std::array::from_fn::<u8, 3, _>(|k| byte(o2, k)), "colour from output 2");
        assert_eq!(r.secondary_value, u64::from(o3 as u32), "PRNG seed from output 3");
    }
}

/// The Vulkan adapter a window would get, as `probe_adapter` requests it.
fn window_adapter_caps() -> Option<Caps> {
    let inst = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).ok()?;
    Some(Caps::of(&adapter))
}

// @spec NC-ZOO-PETRI-VIEW-010
#[test]
fn a_window_adapter_below_the_grid_s_buffer_limits_exits_69_naming_the_limit_before_any_file() {
    let Some(caps) = window_adapter_caps() else {
        eprintln!("window test unavailable: no Vulkan adapter");
        return;
    };
    // The smallest 8192-wide grid whose slot region exceeds the adapter's smaller limit.
    let limit = caps.max_storage_buffer_binding_size.min(caps.max_buffer_size);
    let rows = (limit / 64 / 8192 + 1).max(8);
    if rows > 8191 {
        eprintln!("window test unavailable: the adapter's buffer limits ({limit} B) admit every windowed grid");
        return;
    }
    let Some(x) = display() else { return };
    let dir = scratch("win-limit").join("run");
    let size = format!("8192x{rows}");
    let mut run = spawn(&x, &dir, &["--size", &size]);
    let st = run.wait(30).expect("nc-petri exits");
    let err = stderr_of(&dir);
    if st.code() == Some(69) && !err.contains("max_") {
        eprintln!("window test unavailable: the window could not be opened: {err}");
        return;
    }
    assert_eq!(st.code(), Some(69), "{err}");
    assert!(err.contains("max_storage_buffer_binding_size") || err.contains("max_buffer_size"), "names the limit: {err}");
    assert!(!dir.exists(), "no file is created");
}

// @spec NC-ZOO-PETRI-VIEW-021
#[test]
fn the_window_asks_for_borderless_fullscreen_on_the_chosen_monitor_presented_fifo() {
    // What the window asks of winit and wgpu (src/render/window.rs, comments removed).
    let src = include_str!("../src/render/window.rs");
    let code: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join(" ");
    let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(code.contains("let mon = monitor_info(el);"), "the monitor of §7.1");
    assert!(code.contains(".with_fullscreen(Some(Fullscreen::Borderless(mon.as_ref().map(|(m, _)| m.clone()))))"), "borderless fullscreen on that monitor");
    assert!(code.contains("el.primary_monitor().or_else(|| el.available_monitors().next())"), "the primary monitor, else the first");
    assert_eq!(code.matches("present_mode =").count(), 1);
    assert!(code.contains("config.present_mode = wgpu::PresentMode::Fifo;"));
}

/// The monitor of petri-design §7.1 on the X display: the RandR primary, else the first listed.
fn chosen_monitor() -> Result<(i32, i32, u32, u32), String> {
    let o = std::process::Command::new("xrandr").arg("--listmonitors").output().map_err(|e| format!("xrandr: {e}"))?;
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    // " 0: +*rdp-0 2560/677x1440/381+2560+0  rdp-0": `*` marks the primary.
    let mons: Vec<(bool, (i32, i32, u32, u32))> = text
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let (flag, geo) = (f.nth(1)?, f.next()?);
            let (w, rest) = geo.split_once('/')?;
            let (_, rest) = rest.split_once('x')?;
            let (h, rest) = rest.split_once('/')?;
            let mut p = rest.splitn(3, '+').skip(1);
            Some((flag.contains('*'), (p.next()?.parse().ok()?, p.next()?.parse().ok()?, w.parse().ok()?, h.parse().ok()?)))
        })
        .collect();
    mons.iter().find(|m| m.0).or(mons.first()).map(|m| m.1).ok_or_else(|| format!("no monitor in: {text}"))
}

// @spec NC-ZOO-PETRI-VIEW-021
#[test]
fn on_a_desktop_the_window_is_fullscreen_on_the_chosen_monitor() {
    // Fullscreen is granted by a window manager, which a private Xvfb lacks: this check runs on the
    // desktop's own X display, and only when asked to (NC_ZOO_DESKTOP=1). It injects no input:
    // it reads the window's geometry and state, then closes it as the window manager does.
    if std::env::var("NC_ZOO_DESKTOP").as_deref() != Ok("1") {
        eprintln!("window test unavailable: needs the desktop's window manager; run with NC_ZOO_DESKTOP=1");
        return;
    }
    let name = std::env::var("DISPLAY").unwrap_or_default();
    let x = match Display::attach(&name) {
        Ok(x) => x,
        Err(why) => {
            eprintln!("window test unavailable: {why}");
            return;
        }
    };
    let mon = match chosen_monitor() {
        Ok(m) => m,
        Err(why) => {
            eprintln!("window test unavailable: {why}");
            return;
        }
    };
    let dir = scratch("win-desktop").join("run");
    let mut run = spawn(&x, &dir, &["--size", "64x36"]);
    let win = x.find("nc-petri", 20).unwrap_or_else(|e| panic!("{e}; nc-petri: {}", stderr_of(&dir)));
    // The window manager may take a moment to grant the fullscreen state.
    let fullscreen = || x.drive(&["state", &win.id]).map(|s| s.split_whitespace().any(|a| a == "_NET_WM_STATE_FULLSCREEN")).unwrap_or(false);
    let granted = wait_until(5, fullscreen);
    let now = x.find("nc-petri", 1).unwrap();
    x.close(&win);
    let st = run.wait(20);
    eprintln!("desktop {name}: window {}x{}+{}+{} fullscreen={granted}, chosen monitor {}x{}+{}+{}", now.w, now.h, now.x, now.y, mon.2, mon.3, mon.0, mon.1);
    assert!(granted, "_NET_WM_STATE_FULLSCREEN");
    assert_eq!((now.x, now.y, now.w, now.h), mon, "the window covers the chosen monitor exactly");
    assert_eq!(st.and_then(|s| s.code()), Some(0), "closing the window exits 0: {}", stderr_of(&dir));
}
