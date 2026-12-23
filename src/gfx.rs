use std::ffi::c_void;
use std::ptr::null_mut;

use crate::state::AwakeMode;
use crate::win32::*;

pub(crate) fn make_rounded_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    unsafe {
        let mut path: *mut c_void = null_mut();
        GdipCreatePath(0, &mut path);
        let rad = r.min(w * 0.5).min(h * 0.5).max(0.5);
        let d = rad * 2.0;
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }
}

pub(crate) fn fill_rounded_rect(gfx: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
    unsafe {
        let path = make_rounded_path(x, y, w, h, r);
        let mut brush: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        GdipFillPath(gfx, brush, path);
        GdipDeleteBrush(brush);
        GdipDeletePath(path);
    }
}

pub(crate) fn stroke_rounded_rect(gfx: *mut c_void, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32, width: f32) {
    unsafe {
        let path = make_rounded_path(x, y, w, h, r);
        let mut pen: *mut c_void = null_mut();
        GdipCreatePen1(color, width, UNIT_PIXEL, &mut pen);
        GdipDrawPath(gfx, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);
    }
}

pub(crate) fn fill_ellipse(gfx: *mut c_void, x: f32, y: f32, w: f32, h: f32, color: u32) {
    unsafe {
        let mut brush: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        GdipFillEllipse(gfx, brush, x, y, w, h);
        GdipDeleteBrush(brush);
    }
}

pub(crate) fn draw_line(gfx: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32, color: u32, width: f32) {
    unsafe {
        let mut pen: *mut c_void = null_mut();
        GdipCreatePen1(color, width, UNIT_PIXEL, &mut pen);
        GdipDrawLine(gfx, pen, x1, y1, x2, y2);
        GdipDeletePen(pen);
    }
}

pub(crate) fn draw_power_icon(gfx: *mut c_void, x: f32, y: f32, size: f32, s: f32, mode: AwakeMode, focused_display: bool) {
    let (bg, border, fg) = if mode == AwakeMode::Display || focused_display {
        (0xFF3A2E1A, 0xFF6B5226, 0xFFFFBE4F)
    } else if mode == AwakeMode::System {
        (0xFF1B3A36, 0xFF2D5A54, 0xFF76D6C8)
    } else {
        (0xFF23282E, 0xFF343B44, 0xFF8F98A3)
    };
    fill_rounded_rect(gfx, x, y, size, size, 8.0 * s, bg);
    stroke_rounded_rect(gfx, x, y, size, size, 8.0 * s, border, 1.0 * s);

    let cx = x + size * 0.5;
    let cy = y + size * 0.52;
    let r = size * 0.25;
    let stroke = 1.7 * s;

    unsafe {
        let mut path: *mut c_void = null_mut();
        GdipCreatePath(0, &mut path);
        GdipAddPathArc(path, cx - r, cy - r, r * 2.0, r * 2.0, -50.0, 280.0);
        let mut pen: *mut c_void = null_mut();
        GdipCreatePen1(fg, stroke, UNIT_PIXEL, &mut pen);
        GdipDrawPath(gfx, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);
    }
    draw_line(gfx, cx, cy - r - 1.6 * s, cx, cy - 0.5 * s, fg, stroke);
}

pub(crate) fn draw_center_icon(gfx: *mut c_void, x: f32, y: f32, size: f32, s: f32) {
    fill_rounded_rect(gfx, x, y, size, size, 8.0 * s, 0xFF1B3A36);
    stroke_rounded_rect(gfx, x, y, size, size, 8.0 * s, 0xFF2D5A54, 1.0 * s);

    let p = 6.0 * s;
    let arm = 4.5 * s;
    let c = 0xFF76D6C8;
    let w = 1.4 * s;
    let l = x + p;
    let t = y + p;
    let r = x + size - p;
    let b = y + size - p;

    draw_line(gfx, l, t, l + arm, t, c, w);
    draw_line(gfx, l, t, l, t + arm, c, w);
    draw_line(gfx, r, t, r - arm, t, c, w);
    draw_line(gfx, r, t, r, t + arm, c, w);
    draw_line(gfx, l, b, l + arm, b, c, w);
    draw_line(gfx, l, b, l, b - arm, c, w);
    draw_line(gfx, r, b, r - arm, b, c, w);
    draw_line(gfx, r, b, r, b - arm, c, w);

    let iw = size * 0.36;
    let ih = size * 0.30;
    fill_rounded_rect(gfx, x + (size - iw) * 0.5, y + (size - ih) * 0.5, iw, ih, 2.0 * s, 0xFFB8F2E8);
}

pub(crate) fn create_ui_font_family() -> *mut c_void {
    unsafe {
        let mut fam: *mut c_void = null_mut();
        for name in ["Segoe UI Variable Text", "Segoe UI", "Arial"] {
            let w = to_wide(name);
            if GdipCreateFontFamilyFromName(w.as_ptr(), null_mut(), &mut fam) == 0 && !fam.is_null() {
                return fam;
            }
        }
        fam
    }
}

pub(crate) fn draw_text(
    gfx: *mut c_void,
    family: *mut c_void,
    text: &str,
    size: f32,
    bold: bool,
    color: u32,
    rect: RectF,
    h_align: i32,
    v_align: i32,
    ellipsis: bool,
) {
    unsafe {
        let mut font: *mut c_void = null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if GdipCreateFont(family, size, style, UNIT_PIXEL, &mut font) != 0 || font.is_null() {
            return;
        }
        let mut fmt: *mut c_void = null_mut();
        GdipCreateStringFormat(0, 0, &mut fmt);
        GdipSetStringFormatAlign(fmt, h_align);
        GdipSetStringFormatLineAlign(fmt, v_align);
        if ellipsis {
            GdipSetStringFormatFlags(fmt, FORMAT_FLAG_NOWRAP);
            GdipSetStringFormatTrimming(fmt, TRIMMING_ELLIPSIS_CHAR);
        }
        let mut brush: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        let wide: Vec<u16> = text.encode_utf16().collect();
        GdipDrawString(gfx, wide.as_ptr(), wide.len() as i32, font, &rect, fmt, brush);
        GdipDeleteBrush(brush);
        GdipDeleteStringFormat(fmt);
        GdipDeleteFont(font);
    }
}

fn create_typographic_format() -> *mut c_void {
    unsafe {
        let mut base: *mut c_void = null_mut();
        let mut fmt: *mut c_void = null_mut();
        if GdipStringFormatGetGenericTypographic(&mut base) == 0 && !base.is_null() {
            if GdipCloneStringFormat(base, &mut fmt) == 0 && !fmt.is_null() {
                GdipSetStringFormatFlags(fmt, FORMAT_FLAG_NOWRAP);
                return fmt;
            }
        }
        GdipCreateStringFormat(0, 0, &mut fmt);
        GdipSetStringFormatFlags(fmt, FORMAT_FLAG_NOWRAP);
        fmt
    }
}

pub(crate) fn draw_text_typographic(
    gfx: *mut c_void,
    family: *mut c_void,
    text: &str,
    size: f32,
    bold: bool,
    color: u32,
    rect: RectF,
) {
    unsafe {
        let mut font: *mut c_void = null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if GdipCreateFont(family, size, style, UNIT_PIXEL, &mut font) != 0 || font.is_null() {
            return;
        }
        let fmt = create_typographic_format();
        GdipSetStringFormatAlign(fmt, ALIGN_NEAR);
        GdipSetStringFormatLineAlign(fmt, ALIGN_CENTER);
        let mut brush: *mut c_void = null_mut();
        GdipCreateSolidFill(color, &mut brush);
        let wide: Vec<u16> = text.encode_utf16().collect();
        GdipDrawString(gfx, wide.as_ptr(), wide.len() as i32, font, &rect, fmt, brush);
        GdipDeleteBrush(brush);
        GdipDeleteStringFormat(fmt);
        GdipDeleteFont(font);
    }
}

pub(crate) fn measure_text_typographic(gfx: *mut c_void, family: *mut c_void, text: &str, size: f32, bold: bool) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    unsafe {
        let mut font: *mut c_void = null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if GdipCreateFont(family, size, style, UNIT_PIXEL, &mut font) != 0 || font.is_null() {
            return 0.0;
        }
        let fmt = create_typographic_format();
        let wide: Vec<u16> = text.encode_utf16().collect();
        let layout = RectF { x: 0.0, y: 0.0, w: 1000.0, h: 100.0 };
        let mut bounds = RectF::default();
        GdipMeasureString(gfx, wide.as_ptr(), wide.len() as i32, font, &layout, fmt, &mut bounds, null_mut(), null_mut());
        GdipDeleteStringFormat(fmt);
        GdipDeleteFont(font);
        bounds.w
    }
}

pub(crate) fn measure_text_width(gfx: *mut c_void, family: *mut c_void, text: &str, size: f32, bold: bool) -> f32 {
    unsafe {
        let mut font: *mut c_void = null_mut();
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        if GdipCreateFont(family, size, style, UNIT_PIXEL, &mut font) != 0 || font.is_null() {
            return 80.0;
        }
        let mut fmt: *mut c_void = null_mut();
        GdipCreateStringFormat(0, 0, &mut fmt);
        GdipSetStringFormatFlags(fmt, FORMAT_FLAG_NOWRAP);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let layout = RectF { x: 0.0, y: 0.0, w: 2000.0, h: 100.0 };
        let mut bounds = RectF::default();
        GdipMeasureString(gfx, wide.as_ptr(), wide.len() as i32, font, &layout, fmt, &mut bounds, null_mut(), null_mut());
        GdipDeleteStringFormat(fmt);
        GdipDeleteFont(font);
        bounds.w
    }
}

pub(crate) fn create_tray_icon_for_mode(mode: AwakeMode) -> HICON {
    unsafe {
        let size = 32i32;
        let mut pixels = vec![0u8; (size * size * 4) as usize];
        let mut bmp: *mut c_void = null_mut();
        if GdipCreateBitmapFromScan0(size, size, size * 4, PIXEL_FORMAT_32BPP_PARGB, pixels.as_mut_ptr(), &mut bmp) != 0 {
            return 0;
        }
        let mut gfx: *mut c_void = null_mut();
        if GdipGetImageGraphicsContext(bmp, &mut gfx) == 0 {
            GdipSetSmoothingMode(gfx, SMOOTHING_MODE_ANTIALIAS);
            GdipGraphicsClear(gfx, 0x0000_0000);
            fill_rounded_rect(gfx, 2.0, 3.0, 18.0, 17.0, 4.5, 0xE0467771);
            fill_rounded_rect(gfx, 11.0, 11.0, 19.0, 18.0, 4.5, 0xFF76D6C8);
            stroke_rounded_rect(gfx, 11.0, 11.0, 19.0, 18.0, 4.5, 0xCC122825, 1.2);

            match mode {
                AwakeMode::Off => {}
                AwakeMode::System => {
                    fill_ellipse(gfx, 19.0, 1.0, 12.0, 12.0, 0xFF14171A);
                    fill_ellipse(gfx, 21.0, 3.0, 8.0, 8.0, 0xFF30D158);
                }
                AwakeMode::Display => {
                    fill_ellipse(gfx, 19.0, 1.0, 12.0, 12.0, 0xFF14171A);
                    fill_ellipse(gfx, 21.0, 3.0, 8.0, 8.0, 0xFFFF9F0A);
                }
            }
            GdipDeleteGraphics(gfx);
        }
        let mut hicon: HICON = 0;
        GdipCreateHICONFromBitmap(bmp, &mut hicon);
        GdipDisposeImage(bmp);
        hicon
    }
}