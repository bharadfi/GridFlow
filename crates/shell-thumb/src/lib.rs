//! Explorer thumbnails for documents, drawn by the app's own command line tool.
//!
//! Explorer loads this DLL in its thumbnail host, hands it the file (`IInitializeWithItem`) and asks
//! for a bitmap (`IThumbnailProvider`). The DLL asks the tool installed beside it to draw the first
//! page into a PNG, shrinks that to the size asked for and hands it back. The installer registers it
//! under each of the app's file types, not under the extension itself, so it only applies to files
//! the app is the default for.

#![allow(non_snake_case)]
#![cfg(windows)]

mod config;

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_POINTER, HMODULE, S_FALSE};
use windows::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateDIBSection, DIB_RGB_COLORS, HBITMAP};
use windows::Win32::System::Com::{CoTaskMemFree, IClassFactory, IClassFactory_Impl};
use windows::Win32::System::LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW, GetModuleHandleExW};
use windows::Win32::UI::Shell::{IInitializeWithItem, IInitializeWithItem_Impl, IShellItem, IThumbnailProvider, IThumbnailProvider_Impl, SIGDN_FILESYSPATH, WTSAT_ARGB, WTS_ALPHATYPE};
use windows::core::{BOOL, GUID, HRESULT, Interface, Ref, Result, implement};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// How long the tool may take before the thumbnail is given up on.
const TIMEOUT: Duration = Duration::from_secs(20);

#[implement(IInitializeWithItem, IThumbnailProvider)]
struct Thumbnail {
    path: std::sync::Mutex<Option<PathBuf>>,
}

fn fail() -> windows::core::Error {
    E_FAIL.into()
}

impl IInitializeWithItem_Impl for Thumbnail_Impl {
    fn Initialize(&self, psi: Ref<'_, IShellItem>, _mode: u32) -> Result<()> {
        let item = psi.ok()?;
        let name = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH)? };
        let path = unsafe { name.to_string() };
        unsafe { CoTaskMemFree(Some(name.as_ptr() as *const c_void)) };
        *self.path.lock().map_err(|_| fail())? = Some(PathBuf::from(path.map_err(|_| fail())?));
        Ok(())
    }
}

impl IThumbnailProvider_Impl for Thumbnail_Impl {
    fn GetThumbnail(&self, cx: u32, phbmp: *mut HBITMAP, pdwalpha: *mut WTS_ALPHATYPE) -> Result<()> {
        if phbmp.is_null() || pdwalpha.is_null() {
            return Err(E_POINTER.into());
        }
        let path = self.path.lock().map_err(|_| fail())?.clone().ok_or_else(fail)?;
        let image = draw(&path, cx.clamp(16, 1024)).ok_or_else(fail)?;
        let bitmap = to_bitmap(&image)?;
        unsafe {
            *phbmp = bitmap;
            *pdwalpha = WTSAT_ARGB;
        }
        Ok(())
    }
}

/// A decoded picture: premultiplied BGRA, top row first.
struct Image {
    width: u32,
    height: u32,
    bgra: Vec<u8>,
}

/// The folder this DLL is in, where the tool is.
fn home() -> Option<PathBuf> {
    let mut module = HMODULE::default();
    unsafe {
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, windows::core::PCWSTR(home as *const () as *const u16), &mut module).ok()?;
        let mut buffer = [0u16; 1024];
        let n = GetModuleFileNameW(Some(module), &mut buffer) as usize;
        if n == 0 || n >= buffer.len() {
            return None;
        }
        PathBuf::from(String::from_utf16(&buffer[..n]).ok()?).parent().map(Path::to_path_buf)
    }
}

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// Asks the tool to draw `input`, and shrinks its picture to fit `size`.
fn draw(input: &Path, size: u32) -> Option<Image> {
    let tool = home()?.join(config::TOOL);
    let output = std::env::temp_dir().join(format!("flow-thumb-{}-{}.png", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
    let args = config::arguments(&input.to_string_lossy(), &output.to_string_lossy(), size);
    let mut child = std::process::Command::new(tool)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if start.elapsed() < TIMEOUT => std::thread::sleep(Duration::from_millis(25)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let image = if status.is_some_and(|s| s.success()) { load(&output, size) } else { None };
    let _ = std::fs::remove_file(&output);
    image
}

/// Reads a PNG and box-filters it down to fit `size` on its longer side, never up.
fn load(path: &Path, size: u32) -> Option<Image> {
    let mut decoder = png::Decoder::new(std::fs::File::open(path).ok()?);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let channels = info.color_type.samples();
    let rgba = |i: usize| -> [u8; 4] {
        let p = &buffer[i * channels..(i + 1) * channels];
        match info.color_type {
            png::ColorType::Rgba => [p[0], p[1], p[2], p[3]],
            png::ColorType::Rgb => [p[0], p[1], p[2], 255],
            png::ColorType::GrayscaleAlpha => [p[0], p[0], p[0], p[1]],
            _ => [p[0], p[0], p[0], 255],
        }
    };
    if w == 0 || h == 0 {
        return None;
    }
    let scale = (size as f32 / w.max(h) as f32).min(1.0);
    let (tw, th) = (((w as f32 * scale).round() as usize).max(1), ((h as f32 * scale).round() as usize).max(1));
    let mut bgra = vec![0u8; tw * th * 4];
    for ty in 0..th {
        let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1).min(h));
        for tx in 0..tw {
            let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1).min(w));
            let (mut r, mut g, mut b, mut a, mut n) = (0u32, 0u32, 0u32, 0u32, 0u32);
            for y in y0..y1 {
                for x in x0..x1 {
                    let [pr, pg, pb, pa] = rgba(y * w + x);
                    // Premultiplied, as the shell expects of an ARGB thumbnail.
                    r += pr as u32 * pa as u32 / 255;
                    g += pg as u32 * pa as u32 / 255;
                    b += pb as u32 * pa as u32 / 255;
                    a += pa as u32;
                    n += 1;
                }
            }
            let o = (ty * tw + tx) * 4;
            bgra[o..o + 4].copy_from_slice(&[(b / n) as u8, (g / n) as u8, (r / n) as u8, (a / n) as u8]);
        }
    }
    Some(Image { width: tw as u32, height: th as u32, bgra })
}

fn to_bitmap(image: &Image) -> Result<HBITMAP> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: image.width as i32,
            biHeight: -(image.height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let bitmap = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)? };
    if bits.is_null() {
        return Err(fail());
    }
    unsafe { std::ptr::copy_nonoverlapping(image.bgra.as_ptr(), bits as *mut u8, image.bgra.len()) };
    Ok(bitmap)
}

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<'_, windows::core::IUnknown>, iid: *const GUID, object: *mut *mut c_void) -> Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let provider: IInitializeWithItem = Thumbnail { path: Default::default() }.into();
        unsafe { provider.query(iid, object).ok() }
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllGetClassObject(class: *const GUID, iid: *const GUID, object: *mut *mut c_void) -> HRESULT {
    if class.is_null() || iid.is_null() || object.is_null() {
        return E_POINTER;
    }
    if unsafe { *class } != config::CLSID {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = Factory.into();
    unsafe { factory.query(iid, object) }
}

/// Stays loaded for as long as the shell's host runs.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}
