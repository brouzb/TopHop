use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use crate::gfx::*;
use crate::state::APP;
use crate::win32::*;

pub(crate) fn show_osd(badge: &str, message: &str, badge_bg: u32, badge_fg: u32, target_hwnd: HWND) {
    let osd_hwnd = APP.with(|a| a.borrow().osd.hwnd);
    if osd_hwnd == 0 {
        return;
    }
    let scale = get_dpi_scale_for_hwnd(if target_hwnd != 0 { target_hwnd } else { osd_hwnd });

    let work_rect = unsafe {
        let hmon = if target_hwnd != 0 && IsWindow(target_hwnd) != 0 {
            MonitorFromWindow(target_hwnd, MONITOR_DEFAULTTONEAREST)
        } else {
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST)
        };
        let mut mi: MONITORINFO = zeroed();
        mi.cb_size = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut mi) != 0 {
            mi.rc_work
        } else {
            RECT { left: 0, top: 0, right: 1920, bottom: 1040 }
        }
    };

    let (pill_w, pill_h) = unsafe {
        let mut dummy_px = [0u8; 16];
        let mut bmp: *mut c_void = null_mut();
        GdipCreateBitmapFromScan0(2, 2, 8, PIXEL_FORMAT_32BPP_PARGB, dummy_px.as_mut_ptr(), &mut bmp);
        let mut gfx: *mut c_void = null_mut();
        GdipGetImageGraphicsContext(bmp, &mut gfx);
        let fam = create_ui_font_family();
        let bw = measure_text_width(gfx, fam, badge, 11.5 * scale, true);
        let mw = measure_text_width(gfx, fam, message, 12.5 * scale, false).min(255.0 * scale);
        GdipDeleteFontFamily(fam);
        GdipDeleteGraphics(gfx);
        GdipDisposeImage(bmp);

        let w = (bw + mw + 62.0 * scale).ceil() as i32;
        let h = (52.0 * scale).ceil() as i32;
        (w, h)
    };

    let pos = POINT {
        x: work_rect.left + ((work_rect.right - work_rect.left) - pill_w) / 2,
        y: work_rect.top + ((work_rect.bottom - work_rect.top) - pill_h) / 2,
    };

    APP.with(|a| {
        let mut s = a.borrow_mut();
        s.osd.badge = badge.to_string();
        s.osd.message = message.to_string();
        s.osd.badge_bg = badge_bg;
        s.osd.badge_fg = badge_fg;
        s.osd.alpha = 248;
        s.osd.visible = true;
        s.osd.width = pill_w;
        s.osd.height = pill_h;
        s.osd.pos = pos;
    });

    render_osd(scale);

    unsafe {
        ShowWindow(osd_hwnd, SW_SHOWNOACTIVATE);
        SetWindowPos(osd_hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_TOPMOST_FLAGS);
        KillTimer(osd_hwnd, TIMER_OSD_HOLD);
        KillTimer(osd_hwnd, TIMER_OSD_FADE);
        SetTimer(osd_hwnd, TIMER_OSD_HOLD, 1650, null());
    }
}

pub(crate) fn render_osd(scale: f32) {
    let (hwnd, badge, msg, b_bg, b_fg, alpha, w, h, pos) = APP.with(|a| {
        let o = &a.borrow().osd;
        (o.hwnd, o.badge.clone(), o.message.clone(), o.badge_bg, o.badge_fg, o.alpha, o.width, o.height, o.pos)
    });
    if hwnd == 0 || w <= 0 || h <= 0 {
        return;
    }

    unsafe {
        let screen_dc = GetDC(0);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmi_header.bi_size = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmi_header.bi_width = w;
        bmi.bmi_header.bi_height = -h;
        bmi.bmi_header.bi_planes = 1;
        bmi.bmi_header.bi_bit_count = 32;
        bmi.bmi_header.bi_compression = BI_RGB;

        let mut bits: *mut c_void = null_mut();
        let hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if hbmp != 0 && !bits.is_null() {
            let old = SelectObject(mem_dc, hbmp);
            let mut bmp: *mut c_void = null_mut();
            if GdipCreateBitmapFromScan0(w, h, w * 4, PIXEL_FORMAT_32BPP_PARGB, bits as *mut u8, &mut bmp) == 0 {
                let mut gfx: *mut c_void = null_mut();
                if GdipGetImageGraphicsContext(bmp, &mut gfx) == 0 {
                    GdipSetSmoothingMode(gfx, SMOOTHING_MODE_ANTIALIAS);
                    GdipSetTextRenderingHint(gfx, TEXT_HINT_ANTIALIAS);
                    GdipGraphicsClear(gfx, 0x0000_0000);

                    let pad = 7.0 * scale;
                    let cw = w as f32 - pad * 2.0;
                    let ch = h as f32 - pad * 2.0;
                    let rad = ch * 0.5;

                    fill_rounded_rect(gfx, pad, pad + 3.0 * scale, cw, ch, rad, 0x3800_0000);
                    fill_rounded_rect(gfx, pad, pad + 1.5 * scale, cw, ch, rad, 0x4400_0000);
                    fill_rounded_rect(gfx, pad, pad, cw, ch, rad, 0xF416191D);
                    stroke_rounded_rect(gfx, pad, pad, cw, ch, rad, 0xFF313842, 1.0 * scale);

                    let fam = create_ui_font_family();
                    let bw = measure_text_width(gfx, fam, &badge, 11.5 * scale, true) + 18.0 * scale;
                    let bh = ch - 12.0 * scale;
                    let bx = pad + 7.0 * scale;
                    let by = pad + 6.0 * scale;

                    fill_rounded_rect(gfx, bx, by, bw, bh, bh * 0.5, b_bg);
                    draw_text(
                        gfx,
                        fam,
                        &badge,
                        11.5 * scale,
                        true,
                        b_fg,
                        RectF { x: bx, y: by, w: bw, h: bh },
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );

                    let mx = bx + bw + 9.0 * scale;
                    let mw = (pad + cw - 12.0 * scale - mx).max(20.0);
                    draw_text(
                        gfx,
                        fam,
                        &msg,
                        12.5 * scale,
                        false,
                        0xFFE6E9ED,
                        RectF { x: mx, y: pad, w: mw, h: ch },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    GdipDeleteFontFamily(fam);
                    GdipDeleteGraphics(gfx);
                }
                GdipDisposeImage(bmp);
            }

            let size = SIZE { cx: w, cy: h };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                blend_op: AC_SRC_OVER,
                blend_flags: 0,
                source_constant_alpha: alpha,
                alpha_format: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(hwnd, screen_dc, &pos, &size, mem_dc, &src_pt, 0, &blend, ULW_ALPHA);

            SelectObject(mem_dc, old);
            DeleteObject(hbmp);
        }
        DeleteDC(mem_dc);
        ReleaseDC(0, screen_dc);
    }
}

pub(crate) unsafe extern "system" fn osd_wnd_proc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        WM_TIMER => {
            if wparam == TIMER_OSD_HOLD {
                KillTimer(hwnd, TIMER_OSD_HOLD);
                SetTimer(hwnd, TIMER_OSD_FADE, 16, null());
            } else if wparam == TIMER_OSD_FADE {
                let next_alpha = APP.with(|a| {
                    let mut s = a.borrow_mut();
                    s.osd.alpha = s.osd.alpha.saturating_sub(24);
                    s.osd.alpha
                });
                if next_alpha == 0 {
                    KillTimer(hwnd, TIMER_OSD_FADE);
                    APP.with(|a| a.borrow_mut().osd.visible = false);
                    ShowWindow(hwnd, SW_HIDE);
                } else {
                    let scale = get_dpi_scale_for_hwnd(hwnd);
                    render_osd(scale);
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}