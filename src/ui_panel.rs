use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

use crate::gfx::*;
use crate::state::*;
use crate::win32::*;

const MAX_VISIBLE_TOPMOST: usize = 5;

fn topmost_section_logical_height(topmost_count: usize) -> f32 {
    if topmost_count == 0 {
        return 0.0;
    }
    let vis = topmost_count.min(MAX_VISIBLE_TOPMOST) as f32;
    let overflow = if topmost_count > MAX_VISIBLE_TOPMOST { 16.0 } else { 0.0 };
    // Card height (35 + vis * 31 + overflow) + 10px gap below card
    35.0 + vis * 31.0 + overflow + 10.0
}

pub(crate) fn calc_panel_logical_size(
    pinned_count: usize,
    topmost_count: usize,
    awake: &AwakeUiSnapshot,
) -> (f32, f32) {
    let w = 392.0;
    let top_h = topmost_section_logical_height(topmost_count);
    let list_h = if pinned_count == 0 {
        62.0
    } else {
        (pinned_count as f32) * 40.0 + 6.0
    };
    let awake_h = if awake.input_open {
        92.0
    } else if awake.mode != AwakeMode::Off {
        84.0
    } else {
        56.0
    };
    // Fixed layout sum: margins(24) + top_pad(14) + header(48) + shortcuts(108)
    // + switch_hdr(22) + awake_gap(10) + center_card(90) + footer(38) + bottom_pad(14) = 368
    let h = 368.0 + top_h + list_h + awake_h;
    (w, h)
}

pub(crate) fn hit_test(x: f32, y: f32) -> Option<(usize, HitAction, CursorKind)> {
    APP.with(|a| {
        let s = a.borrow();
        for (i, r) in s.hit_regions.iter().enumerate().rev() {
            if x >= r.rect.x && x <= r.rect.x + r.rect.w && y >= r.rect.y && y <= r.rect.y + r.rect.h {
                return Some((i, r.action.clone(), r.cursor));
            }
        }
        None
    })
}

pub(crate) fn rerender_panel_if_visible() {
    let hwnd = APP.with(|a| a.borrow().panel_hwnd);
    if hwnd != 0 && unsafe { IsWindowVisible(hwnd) != 0 } {
        render_panel(false);
    }
}

pub(crate) fn render_panel(reposition_to_tray: bool) {
    let hwnd = APP.with(|a| a.borrow().panel_hwnd);
    if hwnd == 0 {
        return;
    }

    let (windows, topmost_list, active_hwnd, active_title, hovered_idx, cfg, awake) = APP.with(|a| {
        let s = a.borrow();
        (
            s.windows.clone(),
            s.topmost_windows.clone(),
            s.active_target_hwnd,
            s.active_target_title.clone(),
            s.hovered_idx,
            s.config,
            s.awake.ui_snapshot(),
        )
    });
    let startup_on = is_startup_enabled();

    let scale = get_dpi_scale_for_hwnd(hwnd);
    let (lw, lh) = calc_panel_logical_size(windows.len(), topmost_list.len(), &awake);
    let pw = (lw * scale).ceil() as i32;
    let ph = (lh * scale).ceil() as i32;

    let pos = unsafe {
        if reposition_to_tray {
            let mut cur = POINT::default();
            GetCursorPos(&mut cur);
            let hmon = MonitorFromPoint(cur, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = zeroed();
            mi.cb_size = size_of::<MONITORINFO>() as u32;
            let wa = if GetMonitorInfoW(hmon, &mut mi) != 0 {
                mi.rc_work
            } else {
                RECT { left: 0, top: 0, right: 1920, bottom: 1040 }
            };
            POINT {
                x: (wa.right - pw - (6.0 * scale) as i32).max(wa.left),
                y: (wa.bottom - ph - (4.0 * scale) as i32).max(wa.top),
            }
        } else {
            let mut r = RECT::default();
            GetWindowRect(hwnd, &mut r);
            let old_h = r.bottom - r.top;
            let ny = if old_h > 0 && old_h != ph {
                (r.bottom - ph).max(0)
            } else {
                r.top
            };
            POINT { x: r.left, y: ny }
        }
    };

    let mut regions: Vec<HitRegion> = Vec::with_capacity(42);
    let s = scale;

    unsafe {
        let screen_dc = GetDC(0);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmi_header.bi_size = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmi_header.bi_width = pw;
        bmi.bmi_header.bi_height = -ph;
        bmi.bmi_header.bi_planes = 1;
        bmi.bmi_header.bi_bit_count = 32;
        bmi.bmi_header.bi_compression = BI_RGB;

        let mut bits: *mut c_void = null_mut();
        let hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if hbmp != 0 && !bits.is_null() {
            let old = SelectObject(mem_dc, hbmp);
            let mut bmp: *mut c_void = null_mut();
            if GdipCreateBitmapFromScan0(pw, ph, pw * 4, PIXEL_FORMAT_32BPP_PARGB, bits as *mut u8, &mut bmp) == 0 {
                let mut gfx: *mut c_void = null_mut();
                if GdipGetImageGraphicsContext(bmp, &mut gfx) == 0 {
                    GdipSetSmoothingMode(gfx, SMOOTHING_MODE_ANTIALIAS);
                    GdipSetTextRenderingHint(gfx, TEXT_HINT_ANTIALIAS);
                    GdipGraphicsClear(gfx, 0x0000_0000);

                    let fam = create_ui_font_family();

                    let m = 12.0 * s;
                    let card_x = m;
                    let card_y = m;
                    let card_w = pw as f32 - m * 2.0;
                    let card_h = ph as f32 - m * 2.0;
                    let card_r = 20.0 * s;

                    fill_rounded_rect(gfx, card_x - 1.0 * s, card_y + 5.0 * s, card_w + 2.0 * s, card_h, card_r + 2.0 * s, 0x2400_0000);
                    fill_rounded_rect(gfx, card_x, card_y + 2.5 * s, card_w, card_h, card_r + 1.0 * s, 0x3A00_0000);

                    fill_rounded_rect(gfx, card_x, card_y, card_w, card_h, card_r, 0xFA14171A);
                    stroke_rounded_rect(gfx, card_x, card_y, card_w, card_h, card_r, 0xFF2B3139, 1.0 * s);

                    let pad = 15.0 * s;
                    let ix = card_x + pad;
                    let iw = card_w - pad * 2.0;
                    let mut cy = card_y + 14.0 * s;

                    // --- Header ---
                    regions.push(HitRegion {
                        rect: RectF { x: card_x, y: card_y, w: card_w, h: 56.0 * s },
                        action: HitAction::DragHeader,
                        cursor: CursorKind::Arrow,
                    });

                    let emb_s = 36.0 * s;
                    fill_rounded_rect(gfx, ix, cy, emb_s, emb_s, 10.5 * s, 0xFF1B3A36);
                    stroke_rounded_rect(gfx, ix, cy, emb_s, emb_s, 10.5 * s, 0xFF2D5A54, 1.0 * s);
                    fill_rounded_rect(gfx, ix + 7.5 * s, cy + 8.0 * s, 12.0 * s, 11.0 * s, 3.0 * s, 0xFF4A7E78);
                    fill_rounded_rect(gfx, ix + 14.5 * s, cy + 14.5 * s, 13.0 * s, 12.0 * s, 3.0 * s, 0xFF76D6C8);

                    let tx = ix + emb_s + 11.0 * s;
                    let title_w = measure_text_width(gfx, fam, APP_NAME, 15.2 * s, true);
                    draw_text(
                        gfx,
                        fam,
                        APP_NAME,
                        15.2 * s,
                        true,
                        0xFFE6E9ED,
                        RectF { x: tx, y: cy + 0.5 * s, w: title_w + 6.0 * s, h: 19.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    let badge_x = tx + title_w + 5.0 * s;
                    fill_rounded_rect(gfx, badge_x, cy + 2.5 * s, 36.0 * s, 16.0 * s, 8.0 * s, 0xFF22272D);
                    draw_text(
                        gfx,
                        fam,
                        APP_VER_BADGE,
                        9.8 * s,
                        true,
                        0xFF9AA2AC,
                        RectF { x: badge_x, y: cy + 2.5 * s, w: 36.0 * s, h: 16.0 * s },
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );
                    draw_text(
                        gfx,
                        fam,
                        "Switch, float on top, keep awake & center",
                        10.8 * s,
                        false,
                        0xFF8A939E,
                        RectF { x: tx, y: cy + 19.5 * s, w: 245.0 * s, h: 16.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    let hide_s = 28.0 * s;
                    let hide_rect = RectF { x: ix + iw - hide_s, y: cy + 2.0 * s, w: hide_s, h: hide_s };
                    let hide_idx = regions.len();
                    let hide_hov = hovered_idx == Some(hide_idx);
                    fill_rounded_rect(gfx, hide_rect.x, hide_rect.y, hide_rect.w, hide_rect.h, hide_s * 0.5, if hide_hov { 0xFF313842 } else { 0xFF22272D });
                    draw_line(gfx, hide_rect.x + 9.0 * s, hide_rect.y + hide_s * 0.5, hide_rect.x + hide_s - 9.0 * s, hide_rect.y + hide_s * 0.5, 0xFFC8CFD8, 1.6 * s);
                    regions.push(HitRegion { rect: hide_rect, action: HitAction::Hide, cursor: CursorKind::Hand });

                    cy += 48.0 * s;

                    // --- Live Always-on-Top Pinned Windows Card (per-window unpin ✕) ---
                    if !topmost_list.is_empty() {
                        cy = draw_topmost_card(gfx, fam, ix, cy, iw, s, &topmost_list, hovered_idx, &mut regions);
                    }

                    // --- Shortcuts 2x2 Compact Card ---
                    let sc_h = 98.0 * s;
                    fill_rounded_rect(gfx, ix, cy, iw, sc_h, 15.0 * s, 0xFF1C2025);
                    stroke_rounded_rect(gfx, ix, cy, iw, sc_h, 15.0 * s, 0xFF282E35, 1.0 * s);

                    draw_text(
                        gfx,
                        fam,
                        "QUICK SHORTCUTS",
                        9.5 * s,
                        true,
                        0xFF8A939E,
                        RectF { x: ix + 12.0 * s, y: cy + 8.0 * s, w: 160.0 * s, h: 14.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    let shortcuts = [
                        ("Ctrl", "Win", "Add / Remove", false),
                        ("Alt", "Win", "Hop next", false),
                        ("Win", "~", "Always on top", true),
                        ("Shift", "Win", "Clear list", false),
                    ];

                    let col_gap = 10.0 * s;
                    let col_w = (iw - 24.0 * s - col_gap) * 0.5;
                    for (idx, (k1, k2, title, accent)) in shortcuts.iter().enumerate() {
                        let col = (idx % 2) as f32;
                        let row = (idx / 2) as f32;
                        let cx = ix + 12.0 * s + col * (col_w + col_gap);
                        let ry = cy + 29.0 * s + row * 31.0 * s;
                        let kh = 21.0 * s;

                        let kbg = if *accent { 0xFF1B3A36 } else { 0xFF282D34 };
                        let kbr = if *accent { 0xFF2F615B } else { 0xFF3A414B };
                        let kfg = if *accent { 0xFFB8F2E8 } else { 0xFFE6E9ED };

                        let w1 = if k1.len() >= 4 { 34.0 * s } else { 29.0 * s };
                        fill_rounded_rect(gfx, cx, ry, w1, kh, 6.0 * s, kbg);
                        stroke_rounded_rect(gfx, cx, ry, w1, kh, 6.0 * s, kbr, 1.0 * s);
                        draw_text(gfx, fam, k1, 10.0 * s, true, kfg, RectF { x: cx, y: ry, w: w1, h: kh }, ALIGN_CENTER, ALIGN_CENTER, true);

                        let px = cx + w1 + 1.0 * s;
                        draw_text(gfx, fam, "+", 10.0 * s, false, 0xFF6F7782, RectF { x: px, y: ry, w: 9.0 * s, h: kh }, ALIGN_CENTER, ALIGN_CENTER, true);

                        let x2 = px + 9.0 * s;
                        let w2 = if k2.len() == 1 { 21.0 * s } else { 30.0 * s };
                        fill_rounded_rect(gfx, x2, ry, w2, kh, 6.0 * s, kbg);
                        stroke_rounded_rect(gfx, x2, ry, w2, kh, 6.0 * s, kbr, 1.0 * s);
                        draw_text(gfx, fam, k2, 10.0 * s, true, kfg, RectF { x: x2, y: ry, w: w2, h: kh }, ALIGN_CENTER, ALIGN_CENTER, true);

                        let lx = x2 + w2 + 7.0 * s;
                        let lw_txt = (cx + col_w - lx).max(30.0 * s);
                        draw_text(
                            gfx,
                            fam,
                            title,
                            11.0 * s,
                            *accent,
                            if *accent { 0xFF76D6C8 } else { 0xFFDCE1E7 },
                            RectF { x: lx, y: ry, w: lw_txt, h: kh },
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            true,
                        );
                    }

                    cy += sc_h + 10.0 * s;

                    // --- Quick Switch List Header ---
                    draw_text(
                        gfx,
                        fam,
                        "QUICK SWITCH",
                        9.5 * s,
                        true,
                        0xFF8A939E,
                        RectF { x: ix + 2.0 * s, y: cy, w: 140.0 * s, h: 17.0 * s },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    let cnt_w = 40.0 * s;
                    fill_rounded_rect(gfx, ix + iw - cnt_w, cy, cnt_w, 17.0 * s, 8.5 * s, 0xFF22272D);
                    draw_text(
                        gfx,
                        fam,
                        &format!("{} / {}", windows.len(), MAX_PINNED),
                        10.0 * s,
                        true,
                        0xFFC8CFD8,
                        RectF { x: ix + iw - cnt_w, y: cy, w: cnt_w, h: 17.0 * s },
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );
                    cy += 22.0 * s;

                    // --- Quick Switch List or Empty State ---
                    if windows.is_empty() {
                        let eh = 52.0 * s;
                        fill_rounded_rect(gfx, ix, cy, iw, eh, 13.0 * s, 0xFF191D21);
                        stroke_rounded_rect(gfx, ix, cy, iw, eh, 13.0 * s, 0xFF252B31, 1.0 * s);
                        draw_text(
                            gfx,
                            fam,
                            "No windows in switch list",
                            11.4 * s,
                            true,
                            0xFFC8CFD8,
                            RectF { x: ix + 10.0 * s, y: cy + 8.0 * s, w: iw - 20.0 * s, h: 16.0 * s },
                            ALIGN_CENTER,
                            ALIGN_CENTER,
                            true,
                        );
                        draw_text(
                            gfx,
                            fam,
                            "Press Ctrl + Win on any app to cycle with Alt + Win.",
                            10.0 * s,
                            false,
                            0xFF7D8691,
                            RectF { x: ix + 10.0 * s, y: cy + 26.0 * s, w: iw - 20.0 * s, h: 17.0 * s },
                            ALIGN_CENTER,
                            ALIGN_CENTER,
                            true,
                        );
                        cy += eh + 10.0 * s;
                    } else {
                        for entry in &windows {
                            let row_h = 35.0 * s;
                            let row_rect = RectF { x: ix, y: cy, w: iw, h: row_h };
                            let row_idx = regions.len();
                            let row_hov = hovered_idx == Some(row_idx);

                            fill_rounded_rect(gfx, row_rect.x, row_rect.y, row_rect.w, row_rect.h, 10.5 * s, if row_hov { 0xFF262C34 } else { 0xFF1E2329 });
                            stroke_rounded_rect(gfx, row_rect.x, row_rect.y, row_rect.w, row_rect.h, 10.5 * s, if row_hov { 0xFF3E4753 } else { 0xFF2A3038 }, 1.0 * s);
                            regions.push(HitRegion { rect: row_rect, action: HitAction::FocusWindow(entry.hwnd), cursor: CursorKind::Hand });

                            draw_text(
                                gfx,
                                fam,
                                &entry.title,
                                11.8 * s,
                                false,
                                0xFFE6E9ED,
                                RectF { x: ix + 11.0 * s, y: cy, w: iw - 106.0 * s, h: row_h },
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );

                            let top_w = 54.0 * s;
                            let top_h = 21.0 * s;
                            let top_rect = RectF { x: ix + iw - 33.0 * s - top_w, y: cy + (row_h - top_h) * 0.5, w: top_w, h: top_h };
                            let top_idx = regions.len();
                            let top_hov = hovered_idx == Some(top_idx);
                            let tbg = if entry.is_topmost { 0xFF1B3A36 } else if top_hov { 0xFF2E343D } else { 0xFF252A31 };
                            let tbr = if entry.is_topmost { 0xFF4E9C92 } else if top_hov { 0xFF76D6C8 } else { 0xFF373E47 };
                            let tfg = if entry.is_topmost { 0xFF76D6C8 } else { 0xFF8F98A3 };
                            fill_rounded_rect(gfx, top_rect.x, top_rect.y, top_rect.w, top_rect.h, top_h * 0.5, tbg);
                            stroke_rounded_rect(gfx, top_rect.x, top_rect.y, top_rect.w, top_rect.h, top_h * 0.5, tbr, 1.0 * s);
                            draw_text(gfx, fam, "On Top", 9.6 * s, true, tfg, top_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                            regions.push(HitRegion { rect: top_rect, action: HitAction::ToggleTopMost(entry.hwnd), cursor: CursorKind::Hand });

                            let del_s = 21.0 * s;
                            let del_rect = RectF { x: ix + iw - del_s - 6.0 * s, y: cy + (row_h - del_s) * 0.5, w: del_s, h: del_s };
                            let del_idx = regions.len();
                            let del_hov = hovered_idx == Some(del_idx);
                            if del_hov {
                                fill_rounded_rect(gfx, del_rect.x, del_rect.y, del_rect.w, del_rect.h, del_s * 0.5, 0xFF3F2426);
                            }
                            draw_text(gfx, fam, "✕", 9.8 * s, true, if del_hov { 0xFFF2B8B5 } else { 0xFF8F98A3 }, del_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                            regions.push(HitRegion { rect: del_rect, action: HitAction::RemoveWindow(entry.hwnd), cursor: CursorKind::Hand });

                            cy += 40.0 * s;
                        }
                        cy += 6.0 * s;
                    }

                    // --- Keep Awake Card (Idle / Decimal-Hours Prompt / Active Countdown) ---
                    cy = draw_awake_card(gfx, fam, ix, cy, iw, s, &awake, hovered_idx, &mut regions);

                    // --- Center Active Window Card ---
                    cy = draw_center_card(gfx, fam, ix, cy, iw, s, cfg, active_hwnd, &active_title, hovered_idx, &mut regions);

                    // --- Footer Divider & Controls ---
                    draw_line(gfx, ix, cy, ix + iw, cy, 0xFF252B31, 1.0 * s);
                    cy += 10.0 * s;

                    let sw_h = 28.0 * s;
                    let sw_rect = RectF { x: ix, y: cy, w: 175.0 * s, h: sw_h };
                    let tr_w = 38.0 * s;
                    let tr_h = 20.0 * s;
                    let tr_y = cy + (sw_h - tr_h) * 0.5;
                    fill_rounded_rect(gfx, ix, tr_y, tr_w, tr_h, tr_h * 0.5, if startup_on { 0xFF76D6C8 } else { 0xFF2A2E35 });
                    stroke_rounded_rect(gfx, ix, tr_y, tr_w, tr_h, tr_h * 0.5, if startup_on { 0xFF76D6C8 } else { 0xFF525A66 }, 1.2 * s);
                    let thumb_d = 13.0 * s;
                    let thumb_x = if startup_on { ix + tr_w - thumb_d - 3.5 * s } else { ix + 3.5 * s };
                    fill_ellipse(gfx, thumb_x, tr_y + (tr_h - thumb_d) * 0.5, thumb_d, thumb_d, if startup_on { 0xFF0E2522 } else { 0xFF9AA2AC });
                    draw_text(
                        gfx,
                        fam,
                        "Start with Windows",
                        11.0 * s,
                        false,
                        0xFFC8CFD8,
                        RectF { x: ix + tr_w + 9.0 * s, y: cy, w: 130.0 * s, h: sw_h },
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    regions.push(HitRegion { rect: sw_rect, action: HitAction::ToggleStartup, cursor: CursorKind::Hand });

                    let ex_w = 54.0 * s;
                    let ex_rect = RectF { x: ix + iw - ex_w, y: cy, w: ex_w, h: sw_h };
                    let ex_idx = regions.len();
                    let ex_hov = hovered_idx == Some(ex_idx);
                    fill_rounded_rect(gfx, ex_rect.x, ex_rect.y, ex_rect.w, ex_rect.h, sw_h * 0.5, if ex_hov { 0xFF46282B } else { 0xFF321F21 });
                    stroke_rounded_rect(gfx, ex_rect.x, ex_rect.y, ex_rect.w, ex_rect.h, sw_h * 0.5, 0xFF4E2E31, 1.0 * s);
                    draw_text(gfx, fam, "Exit", 11.0 * s, true, 0xFFF2B8B5, ex_rect, ALIGN_CENTER, ALIGN_CENTER, true);
                    regions.push(HitRegion { rect: ex_rect, action: HitAction::Exit, cursor: CursorKind::Hand });

                    let cl_w = 58.0 * s;
                    let cl_rect = RectF { x: ex_rect.x - cl_w - 7.0 * s, y: cy, w: cl_w, h: sw_h };
                    let cl_enabled = !windows.is_empty();
                    let cl_idx = regions.len();
                    let cl_hov = cl_enabled && hovered_idx == Some(cl_idx);
                    fill_rounded_rect(
                        gfx,
                        cl_rect.x,
                        cl_rect.y,
                        cl_rect.w,
                        cl_rect.h,
                        sw_h * 0.5,
                        if cl_hov { 0xFF2F363E } else { 0xFF22272D },
                    );
                    draw_text(
                        gfx,
                        fam,
                        "Clear",
                        11.0 * s,
                        true,
                        if cl_enabled { 0xFFC8CFD8 } else { 0xFF5D656F },
                        cl_rect,
                        ALIGN_CENTER,
                        ALIGN_CENTER,
                        true,
                    );
                    if cl_enabled {
                        regions.push(HitRegion { rect: cl_rect, action: HitAction::ClearAll, cursor: CursorKind::Hand });
                    }

                    GdipDeleteFontFamily(fam);
                    GdipDeleteGraphics(gfx);
                }
                GdipDisposeImage(bmp);
            }

            let size = SIZE { cx: pw, cy: ph };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                blend_op: AC_SRC_OVER,
                blend_flags: 0,
                source_constant_alpha: 255,
                alpha_format: AC_SRC_ALPHA,
            };
            UpdateLayeredWindow(hwnd, screen_dc, &pos, &size, mem_dc, &src_pt, 0, &blend, ULW_ALPHA);

            SelectObject(mem_dc, old);
            DeleteObject(hbmp);
        }
        DeleteDC(mem_dc);
        ReleaseDC(0, screen_dc);
    }

    APP.with(|a| a.borrow_mut().hit_regions = regions);
}

fn draw_topmost_card(
    gfx: *mut c_void,
    fam: *mut c_void,
    ix: f32,
    cy: f32,
    iw: f32,
    s: f32,
    topmost_list: &[TopMostEntry],
    hovered_idx: Option<usize>,
    regions: &mut Vec<HitRegion>,
) -> f32 {
    let total = topmost_list.len();
    let vis = total.min(MAX_VISIBLE_TOPMOST);
    let has_overflow = total > MAX_VISIBLE_TOPMOST;
    let card_h = (35.0 + (vis as f32) * 31.0 + if has_overflow { 16.0 } else { 0.0 }) * s;

    fill_rounded_rect(gfx, ix, cy, iw, card_h, 15.0 * s, 0xFF152524);
    stroke_rounded_rect(gfx, ix, cy, iw, card_h, 15.0 * s, 0xFF284F4A, 1.0 * s);

    // Header row inside Always on Top card
    let hdr_y = cy + 7.5 * s;
    let hdr_h = 18.0 * s;
    fill_ellipse(gfx, ix + 12.0 * s, hdr_y + (hdr_h - 7.0 * s) * 0.5, 7.0 * s, 7.0 * s, 0xFF76D6C8);
    draw_text(
        gfx,
        fam,
        "ALWAYS ON TOP",
        9.4 * s,
        true,
        0xFF76D6C8,
        RectF { x: ix + 24.0 * s, y: hdr_y, w: 94.0 * s, h: hdr_h },
        ALIGN_NEAR,
        ALIGN_CENTER,
        true,
    );

    let badge_x = ix + 114.0 * s;
    let badge_w = 22.0 * s;
    fill_rounded_rect(gfx, badge_x, hdr_y + 1.5 * s, badge_w, 15.0 * s, 7.5 * s, 0xFF203D3A);
    draw_text(
        gfx,
        fam,
        &total.to_string(),
        9.4 * s,
        true,
        0xFFB8F2E8,
        RectF { x: badge_x, y: hdr_y + 1.5 * s, w: badge_w, h: 15.0 * s },
        ALIGN_CENTER,
        ALIGN_CENTER,
        true,
    );

    if total >= 2 {
        let ub_w = 62.0 * s;
        let ub_h = 19.0 * s;
        let ub_rect = RectF { x: ix + iw - 10.0 * s - ub_w, y: cy + 7.0 * s, w: ub_w, h: ub_h };
        let ub_idx = regions.len();
        let ub_hov = hovered_idx == Some(ub_idx);
        fill_rounded_rect(gfx, ub_rect.x, ub_rect.y, ub_rect.w, ub_rect.h, ub_h * 0.5, if ub_hov { 0xFF2F5E58 } else { 0xFF20423E });
        draw_text(gfx, fam, "Unpin all", 9.6 * s, true, 0xFFDDFBF6, ub_rect, ALIGN_CENTER, ALIGN_CENTER, true);
        regions.push(HitRegion { rect: ub_rect, action: HitAction::UnpinAllTopMost, cursor: CursorKind::Hand });
    } else {
        draw_text(
            gfx,
            fam,
            "Click ✕ to unpin",
            9.2 * s,
            false,
            0xFF6B9C95,
            RectF { x: ix + iw - 96.0 * s, y: hdr_y, w: 86.0 * s, h: hdr_h },
            ALIGN_FAR,
            ALIGN_CENTER,
            true,
        );
    }

    // Individual pinned window rows with dedicated ✕ unpin button
    let mut ry = cy + 31.0 * s;
    let row_h = 27.0 * s;
    let row_x = ix + 10.0 * s;
    let row_w = iw - 20.0 * s;

    for entry in topmost_list.iter().take(MAX_VISIBLE_TOPMOST) {
        let row_rect = RectF { x: row_x, y: ry, w: row_w, h: row_h };
        let row_idx = regions.len();
        let row_hov = hovered_idx == Some(row_idx);

        fill_rounded_rect(gfx, row_rect.x, row_rect.y, row_rect.w, row_rect.h, 8.5 * s, if row_hov { 0xFF223D3A } else { 0xFF1A302E });
        stroke_rounded_rect(gfx, row_rect.x, row_rect.y, row_rect.w, row_rect.h, 8.5 * s, if row_hov { 0xFF3F736C } else { 0xFF264743 }, 1.0 * s);
        regions.push(HitRegion { rect: row_rect, action: HitAction::FocusWindow(entry.hwnd), cursor: CursorKind::Hand });

        // Small glowing pin indicator dot
        fill_ellipse(gfx, row_x + 9.0 * s, ry + (row_h - 5.5 * s) * 0.5, 5.5 * s, 5.5 * s, 0xFF76D6C8);

        draw_text(
            gfx,
            fam,
            &entry.title,
            11.2 * s,
            false,
            0xFFEAF7F5,
            RectF { x: row_x + 21.0 * s, y: ry, w: row_w - 50.0 * s, h: row_h },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        let unpin_s = 20.0 * s;
        let unpin_rect = RectF {
            x: row_x + row_w - unpin_s - 4.5 * s,
            y: ry + (row_h - unpin_s) * 0.5,
            w: unpin_s,
            h: unpin_s,
        };
        let unpin_idx = regions.len();
        let unpin_hov = hovered_idx == Some(unpin_idx);
        fill_rounded_rect(
            gfx,
            unpin_rect.x,
            unpin_rect.y,
            unpin_rect.w,
            unpin_rect.h,
            unpin_s * 0.5,
            if unpin_hov { 0xFF4C2528 } else { 0xFF213C39 },
        );
        draw_text(
            gfx,
            fam,
            "✕",
            9.2 * s,
            true,
            if unpin_hov { 0xFFF6C2BF } else { 0xFF9AC6BF },
            unpin_rect,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        regions.push(HitRegion {
            rect: unpin_rect,
            action: HitAction::UnpinTopMost(entry.hwnd),
            cursor: CursorKind::Hand,
        });

        ry += 31.0 * s;
    }

    if has_overflow {
        let more = total - MAX_VISIBLE_TOPMOST;
        draw_text(
            gfx,
            fam,
            &format!("+{more} more in right-click tray menu"),
            9.4 * s,
            false,
            0xFF79A8A1,
            RectF { x: ix + 10.0 * s, y: ry - 1.0 * s, w: iw - 20.0 * s, h: 14.0 * s },
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
    }

    cy + card_h + 10.0 * s
}

fn draw_awake_card(
    gfx: *mut c_void,
    fam: *mut c_void,
    ix: f32,
    cy: f32,
    iw: f32,
    s: f32,
    awake: &AwakeUiSnapshot,
    hovered_idx: Option<usize>,
    regions: &mut Vec<HitRegion>,
) -> f32 {
    if awake.input_open {
        let aw_h = 92.0 * s;
        let parsed = parse_hours_input(&awake.input_text);
        let is_valid = matches!(parsed, ParsedHours::Valid(_));

        let (aw_bg, aw_border) = if awake.keep_display {
            (0xFF211C15, 0xFF8C6627)
        } else {
            (0xFF172323, 0xFF3C7C74)
        };
        fill_rounded_rect(gfx, ix, cy, iw, aw_h, 15.0 * s, aw_bg);
        stroke_rounded_rect(gfx, ix, cy, iw, aw_h, 15.0 * s, aw_border, 1.15 * s);

        draw_power_icon(
            gfx,
            ix + 12.0 * s,
            cy + 11.0 * s,
            28.0 * s,
            s,
            if awake.keep_display { AwakeMode::Display } else { AwakeMode::System },
            awake.keep_display,
        );

        let title_txt = if awake.keep_display {
            "Keep Display Awake · Enter hours"
        } else {
            "Keep System Awake · Enter hours"
        };
        draw_text(
            gfx,
            fam,
            title_txt,
            11.5 * s,
            true,
            if awake.keep_display { 0xFFFFD485 } else { 0xFFB8F2E8 },
            RectF { x: ix + 49.0 * s, y: cy + 9.0 * s, w: iw - 92.0 * s, h: 16.0 * s },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        let (hint_txt, hint_col) = match parsed {
            ParsedHours::Valid(secs) => {
                let dur = format_human_duration(secs);
                if awake.keep_display {
                    (format!("= {dur} · screen & auto-lock also blocked"), 0xFFFFBE4F)
                } else {
                    (format!("= {dur} · sleep blocked, lock normal"), 0xFF76D6C8)
                }
            }
            ParsedHours::TooLong => ("Maximum is 24 hours".to_string(), 0xFFF2B8B5),
            ParsedHours::TooShort => ("Enter at least 0.01 hours (36 sec)".to_string(), 0xFFF2B8B5),
            ParsedHours::Invalid => ("Type a number in hours (e.g. .5 or 1.5)".to_string(), 0xFFF2B8B5),
            ParsedHours::Empty => {
                if awake.input_error {
                    ("Type hours first (e.g. .5, 1.5, 2)".to_string(), 0xFFF2B8B5)
                } else {
                    ("Type hours (e.g. .5, 1.1, 2) · Enter to start".to_string(), 0xFF83909A)
                }
            }
        };
        draw_text(
            gfx,
            fam,
            &hint_txt,
            9.8 * s,
            matches!(parsed, ParsedHours::Valid(_)),
            hint_col,
            RectF { x: ix + 49.0 * s, y: cy + 25.0 * s, w: iw - 90.0 * s, h: 14.0 * s },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        let can_s = 24.0 * s;
        let can_rect = RectF { x: ix + iw - 12.0 * s - can_s, y: cy + 11.0 * s, w: can_s, h: can_s };
        let can_idx = regions.len();
        let can_hov = hovered_idx == Some(can_idx);
        fill_rounded_rect(gfx, can_rect.x, can_rect.y, can_rect.w, can_rect.h, can_s * 0.5, if can_hov { 0xFF333B44 } else { 0xFF232930 });
        draw_text(gfx, fam, "✕", 9.6 * s, true, if can_hov { 0xFFE6E9ED } else { 0xFF96A1AC }, can_rect, ALIGN_CENTER, ALIGN_CENTER, true);
        regions.push(HitRegion { rect: can_rect, action: HitAction::CancelAwakeInput, cursor: CursorKind::Hand });

        let row_y = cy + 49.0 * s;
        let row_h = 30.0 * s;
        let disp_w = 76.0 * s;
        let start_w = 68.0 * s;
        let gap = 7.0 * s;
        let box_w = iw - 24.0 * s - disp_w - start_w - gap * 2.0;
        let box_rect = RectF { x: ix + 12.0 * s, y: row_y, w: box_w, h: row_h };

        let box_border = if awake.input_error || matches!(parsed, ParsedHours::TooLong | ParsedHours::TooShort | ParsedHours::Invalid) {
            0xFFE06C68
        } else if awake.keep_display {
            0xFFFFB340
        } else {
            0xFF76D6C8
        };
        fill_rounded_rect(gfx, box_rect.x, box_rect.y, box_rect.w, box_rect.h, 10.0 * s, 0xFF101317);
        stroke_rounded_rect(gfx, box_rect.x, box_rect.y, box_rect.w, box_rect.h, 10.0 * s, box_border, 1.35 * s);
        regions.push(HitRegion { rect: box_rect, action: HitAction::FocusAwakeInput, cursor: CursorKind::IBeam });

        draw_text(
            gfx,
            fam,
            "hrs",
            10.2 * s,
            true,
            0xFF697582,
            RectF { x: box_rect.x + box_rect.w - 30.0 * s, y: box_rect.y, w: 22.0 * s, h: box_rect.h },
            ALIGN_FAR,
            ALIGN_CENTER,
            true,
        );

        let text_x = box_rect.x + 10.0 * s;
        let text_max_w = box_rect.w - 42.0 * s;
        let text_size = 12.5 * s;

        if awake.input_text.is_empty() {
            draw_text_typographic(
                gfx,
                fam,
                "e.g. .5, 1.5",
                11.2 * s,
                false,
                0xFF59636E,
                RectF { x: text_x + 2.0 * s, y: box_rect.y, w: text_max_w, h: box_rect.h },
            );
            if awake.caret_visible {
                let caret_col = if awake.keep_display { 0xFFFFB340 } else { 0xFF76D6C8 };
                draw_line(gfx, text_x + 0.5 * s, box_rect.y + 7.0 * s, text_x + 0.5 * s, box_rect.y + box_rect.h - 7.0 * s, caret_col, 1.6 * s);
            }
        } else {
            let full_w = measure_text_typographic(gfx, fam, &awake.input_text, text_size, true).min(text_max_w);
            if awake.input_select_all {
                let sel_col = if awake.keep_display { 0x55FFB340 } else { 0x5576D6C8 };
                fill_rounded_rect(gfx, text_x - 2.0 * s, box_rect.y + 6.0 * s, full_w + 4.0 * s, box_rect.h - 12.0 * s, 4.0 * s, sel_col);
            }
            draw_text_typographic(
                gfx,
                fam,
                &awake.input_text,
                text_size,
                true,
                0xFFF2F5F8,
                RectF { x: text_x, y: box_rect.y, w: text_max_w, h: box_rect.h },
            );
            if awake.caret_visible && !awake.input_select_all {
                let cur_idx = awake.input_cursor.min(awake.input_text.len());
                let prefix = &awake.input_text[..cur_idx];
                let cx_off = measure_text_typographic(gfx, fam, prefix, text_size, true).min(text_max_w);
                let caret_x = text_x + cx_off + 0.8 * s;
                let caret_col = if awake.keep_display { 0xFFFFB340 } else { 0xFF76D6C8 };
                draw_line(gfx, caret_x, box_rect.y + 7.0 * s, caret_x, box_rect.y + box_rect.h - 7.0 * s, caret_col, 1.6 * s);
            }
        }

        let disp_rect = RectF { x: box_rect.x + box_rect.w + gap, y: row_y, w: disp_w, h: row_h };
        draw_display_toggle_chip(gfx, fam, disp_rect, s, awake.keep_display, hovered_idx, regions);

        let start_rect = RectF { x: disp_rect.x + disp_w + gap, y: row_y, w: start_w, h: row_h };
        let st_idx = regions.len();
        let st_hov = is_valid && hovered_idx == Some(st_idx);
        let (sbg, sfg) = if !is_valid {
            (0xFF242A30, 0xFF5F6974)
        } else if awake.keep_display {
            (if st_hov { 0xFFFFC566 } else { 0xFFFFB340 }, 0xFF221706)
        } else {
            (if st_hov { 0xFF8BE2D5 } else { 0xFF76D6C8 }, 0xFF0E2522)
        };
        fill_rounded_rect(gfx, start_rect.x, start_rect.y, start_rect.w, start_rect.h, row_h * 0.5, sbg);
        draw_text(gfx, fam, "Start", 11.0 * s, true, sfg, start_rect, ALIGN_CENTER, ALIGN_CENTER, true);
        regions.push(HitRegion {
            rect: start_rect,
            action: HitAction::ConfirmAwakeInput,
            cursor: if is_valid { CursorKind::Hand } else { CursorKind::Arrow },
        });

        cy + aw_h + 10.0 * s
    } else if awake.mode != AwakeMode::Off {
        let aw_h = 84.0 * s;
        let (aw_bg, aw_border) = if awake.mode == AwakeMode::Display {
            (0xFF241E16, 0xFF5D4622)
        } else {
            (0xFF172725, 0xFF2C5752)
        };
        fill_rounded_rect(gfx, ix, cy, iw, aw_h, 15.0 * s, aw_bg);
        stroke_rounded_rect(gfx, ix, cy, iw, aw_h, 15.0 * s, aw_border, 1.0 * s);

        draw_power_icon(gfx, ix + 12.0 * s, cy + 11.0 * s, 28.0 * s, s, awake.mode, false);

        let (aw_title, aw_sub, aw_title_col) = if awake.mode == AwakeMode::Display {
            (
                format!("Display Awake · {}", format_hms(awake.remaining_secs)),
                "Sleep, screen & auto-lock blocked",
                0xFFFFD485,
            )
        } else {
            (
                format!("System Awake · {}", format_hms(awake.remaining_secs)),
                "Sleep blocked · display & lock normal",
                0xFFB8F2E8,
            )
        };

        draw_text(
            gfx,
            fam,
            &aw_title,
            11.8 * s,
            true,
            aw_title_col,
            RectF { x: ix + 49.0 * s, y: cy + 9.0 * s, w: 205.0 * s, h: 16.0 * s },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        draw_text(
            gfx,
            fam,
            aw_sub,
            9.8 * s,
            false,
            0xFF83909A,
            RectF { x: ix + 49.0 * s, y: cy + 25.0 * s, w: 210.0 * s, h: 14.0 * s },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        let st_w = 56.0 * s;
        let st_h = 25.0 * s;
        let st_rect = RectF { x: ix + iw - 12.0 * s - st_w, y: cy + 12.0 * s, w: st_w, h: st_h };
        let st_idx = regions.len();
        let st_hov = hovered_idx == Some(st_idx);
        fill_rounded_rect(gfx, st_rect.x, st_rect.y, st_rect.w, st_rect.h, st_h * 0.5, if st_hov { 0xFF4C2B2F } else { 0xFF382124 });
        stroke_rounded_rect(gfx, st_rect.x, st_rect.y, st_rect.w, st_rect.h, st_h * 0.5, 0xFF5D3439, 1.0 * s);
        draw_text(gfx, fam, "Stop", 10.6 * s, true, 0xFFF2B8B5, st_rect, ALIGN_CENTER, ALIGN_CENTER, true);
        regions.push(HitRegion { rect: st_rect, action: HitAction::StopAwake, cursor: CursorKind::Hand });

        let aw_opt_y = cy + 48.0 * s;
        let aw_opt_h = 22.0 * s;

        let chg_w = 92.0 * s;
        let chg_rect = RectF { x: ix + 12.0 * s, y: aw_opt_y, w: chg_w, h: aw_opt_h };
        let chg_idx = regions.len();
        let chg_hov = hovered_idx == Some(chg_idx);
        fill_rounded_rect(gfx, chg_rect.x, chg_rect.y, chg_rect.w, chg_rect.h, aw_opt_h * 0.5, if chg_hov { 0xFF2B353A } else { 0xFF21292D });
        stroke_rounded_rect(gfx, chg_rect.x, chg_rect.y, chg_rect.w, chg_rect.h, aw_opt_h * 0.5, if chg_hov { 0xFF4E626A } else { 0xFF323E45 }, 1.0 * s);
        draw_text(gfx, fam, "Change time", 9.8 * s, true, 0xFFC8CFD8, chg_rect, ALIGN_CENTER, ALIGN_CENTER, true);
        regions.push(HitRegion { rect: chg_rect, action: HitAction::OpenAwakeInput, cursor: CursorKind::Hand });

        let disp_w = 78.0 * s;
        let disp_rect = RectF { x: ix + iw - 12.0 * s - disp_w, y: aw_opt_y, w: disp_w, h: aw_opt_h };
        draw_display_toggle_chip(gfx, fam, disp_rect, s, awake.keep_display, hovered_idx, regions);

        if awake.total_secs > 0 {
            let bar_x = ix + 14.0 * s;
            let bar_w = iw - 28.0 * s;
            let bar_y = cy + aw_h - 6.0 * s;
            let bar_h = 2.6 * s;
            let ratio = (awake.remaining_secs as f32 / awake.total_secs as f32).clamp(0.0, 1.0);
            let fill_col = if awake.mode == AwakeMode::Display { 0xFFFFB340 } else { 0xFF76D6C8 };
            fill_rounded_rect(gfx, bar_x, bar_y, bar_w, bar_h, bar_h * 0.5, 0xFF263035);
            if ratio > 0.01 {
                fill_rounded_rect(gfx, bar_x, bar_y, (bar_w * ratio).max(bar_h), bar_h, bar_h * 0.5, fill_col);
            }
        }

        cy + aw_h + 10.0 * s
    } else {
        let aw_h = 56.0 * s;
        let card_rect = RectF { x: ix, y: cy, w: iw, h: aw_h };
        let card_idx = regions.len();
        let card_hov = hovered_idx == Some(card_idx);

        fill_rounded_rect(gfx, card_rect.x, card_rect.y, card_rect.w, card_rect.h, 15.0 * s, if card_hov { 0xFF1F262B } else { 0xFF1A1F24 });
        stroke_rounded_rect(gfx, card_rect.x, card_rect.y, card_rect.w, card_rect.h, 15.0 * s, if card_hov { 0xFF394952 } else { 0xFF283037 }, 1.0 * s);
        regions.push(HitRegion { rect: card_rect, action: HitAction::OpenAwakeInput, cursor: CursorKind::Hand });

        draw_power_icon(gfx, ix + 12.0 * s, cy + (aw_h - 28.0 * s) * 0.5, 28.0 * s, s, AwakeMode::Off, false);

        draw_text(
            gfx,
            fam,
            "Keep Awake",
            11.8 * s,
            true,
            0xFFE6E9ED,
            RectF { x: ix + 49.0 * s, y: cy + 11.0 * s, w: 180.0 * s, h: 16.0 * s },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        draw_text(
            gfx,
            fam,
            "Click to set hours · auto-stops",
            9.8 * s,
            false,
            0xFF83909A,
            RectF { x: ix + 49.0 * s, y: cy + 27.5 * s, w: 190.0 * s, h: 14.0 * s },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        let set_w = 78.0 * s;
        let set_h = 27.0 * s;
        let set_rect = RectF { x: ix + iw - 12.0 * s - set_w, y: cy + (aw_h - set_h) * 0.5, w: set_w, h: set_h };
        fill_rounded_rect(gfx, set_rect.x, set_rect.y, set_rect.w, set_rect.h, set_h * 0.5, if card_hov { 0xFF224743 } else { 0xFF1B3532 });
        stroke_rounded_rect(gfx, set_rect.x, set_rect.y, set_rect.w, set_rect.h, set_h * 0.5, if card_hov { 0xFF4E9C92 } else { 0xFF2D5A54 }, 1.0 * s);
        draw_text(gfx, fam, "Set Hours", 10.4 * s, true, 0xFF9EE8DC, set_rect, ALIGN_CENTER, ALIGN_CENTER, true);

        cy + aw_h + 10.0 * s
    }
}

fn draw_display_toggle_chip(
    gfx: *mut c_void,
    fam: *mut c_void,
    rect: RectF,
    s: f32,
    keep_display: bool,
    hovered_idx: Option<usize>,
    regions: &mut Vec<HitRegion>,
) {
    let disp_idx = regions.len();
    let disp_hov = hovered_idx == Some(disp_idx);
    let (dbg, dbr, dot_col, dfg) = if keep_display {
        (0xFF3F3017, 0xFFB8832E, 0xFFFFB340, 0xFFFFD485)
    } else if disp_hov {
        (0xFF2B333B, 0xFF495663, 0xFF7D8691, 0xFFC8CFD8)
    } else {
        (0xFF22282E, 0xFF313942, 0xFF56606A, 0xFF96A1AC)
    };
    fill_rounded_rect(gfx, rect.x, rect.y, rect.w, rect.h, rect.h * 0.5, dbg);
    stroke_rounded_rect(gfx, rect.x, rect.y, rect.w, rect.h, rect.h * 0.5, dbr, 1.0 * s);
    fill_ellipse(gfx, rect.x + 8.5 * s, rect.y + (rect.h - 6.0 * s) * 0.5, 6.0 * s, 6.0 * s, dot_col);
    draw_text(
        gfx,
        fam,
        "Display",
        9.9 * s,
        keep_display,
        dfg,
        RectF { x: rect.x + 18.0 * s, y: rect.y, w: rect.w - 22.0 * s, h: rect.h },
        ALIGN_NEAR,
        ALIGN_CENTER,
        true,
    );
    regions.push(HitRegion {
        rect,
        action: HitAction::ToggleAwakeDisplay,
        cursor: CursorKind::Hand,
    });
}

fn draw_center_card(
    gfx: *mut c_void,
    fam: *mut c_void,
    ix: f32,
    cy: f32,
    iw: f32,
    s: f32,
    cfg: crate::config::AppConfig,
    active_hwnd: HWND,
    active_title: &str,
    hovered_idx: Option<usize>,
    regions: &mut Vec<HitRegion>,
) -> f32 {
    let cc_h = 80.0 * s;
    let has_target = active_hwnd != 0 && !active_title.is_empty();

    fill_rounded_rect(gfx, ix, cy, iw, cc_h, 15.0 * s, 0xFF1A2125);
    stroke_rounded_rect(gfx, ix, cy, iw, cc_h, 15.0 * s, 0xFF28353B, 1.0 * s);

    draw_center_icon(gfx, ix + 12.0 * s, cy + 11.0 * s, 28.0 * s, s);

    draw_text(
        gfx,
        fam,
        "Center Active Window",
        11.8 * s,
        true,
        0xFFE6E9ED,
        RectF { x: ix + 49.0 * s, y: cy + 9.0 * s, w: 196.0 * s, h: 16.0 * s },
        ALIGN_NEAR,
        ALIGN_CENTER,
        true,
    );

    let sub_txt = if has_target {
        format!("Target: {active_title} · restores max")
    } else {
        "Focus any app window to center & resize".to_string()
    };
    draw_text(
        gfx,
        fam,
        &sub_txt,
        9.8 * s,
        false,
        if has_target { 0xFF93B3AE } else { 0xFF7D8892 },
        RectF { x: ix + 49.0 * s, y: cy + 25.0 * s, w: 200.0 * s, h: 14.0 * s },
        ALIGN_NEAR,
        ALIGN_CENTER,
        true,
    );

    let cbtn_w = 68.0 * s;
    let cbtn_h = 27.0 * s;
    let cbtn_rect = RectF { x: ix + iw - 12.0 * s - cbtn_w, y: cy + 11.0 * s, w: cbtn_w, h: cbtn_h };
    let cbtn_idx = regions.len();
    let cbtn_hov = has_target && hovered_idx == Some(cbtn_idx);
    let (cbg, cfg_col) = if has_target {
        (if cbtn_hov { 0xFF8BE2D5 } else { 0xFF76D6C8 }, 0xFF0E2522)
    } else {
        (0xFF252B31, 0xFF636D78)
    };
    fill_rounded_rect(gfx, cbtn_rect.x, cbtn_rect.y, cbtn_rect.w, cbtn_rect.h, cbtn_h * 0.5, cbg);
    draw_text(gfx, fam, "Center", 11.0 * s, true, cfg_col, cbtn_rect, ALIGN_CENTER, ALIGN_CENTER, true);
    if has_target {
        regions.push(HitRegion { rect: cbtn_rect, action: HitAction::CenterWindows, cursor: CursorKind::Hand });
    }

    // Clean full-width size preset bar (60% / 70% / 75% / 85% / 90%)
    let opt_y = cy + 48.0 * s;
    let opt_h = 21.0 * s;
    draw_text(
        gfx,
        fam,
        "Size",
        9.8 * s,
        true,
        0xFF7D8B95,
        RectF { x: ix + 12.0 * s, y: opt_y, w: 28.0 * s, h: opt_h },
        ALIGN_NEAR,
        ALIGN_CENTER,
        true,
    );

    let presets: &[u32] = &[60, 70, 75, 85, 90];
    let avail_w = iw - 54.0 * s;
    let chip_gap = 6.0 * s;
    let chip_w = (avail_w - chip_gap * ((presets.len() - 1) as f32)) / (presets.len() as f32);
    let mut chip_x = ix + 42.0 * s;

    for &pct in presets {
        let cr = RectF { x: chip_x, y: opt_y, w: chip_w, h: opt_h };
        let c_idx = regions.len();
        let c_hov = hovered_idx == Some(c_idx);
        let active = cfg.ratio_percent == pct;
        let bg = if active { 0xFF1B3A36 } else if c_hov { 0xFF283037 } else { 0xFF21272D };
        let br = if active { 0xFF4E9C92 } else if c_hov { 0xFF44515C } else { 0xFF2F3740 };
        let fg = if active { 0xFFB8F2E8 } else { 0xFF96A1AC };
        fill_rounded_rect(gfx, cr.x, cr.y, cr.w, cr.h, opt_h * 0.5, bg);
        stroke_rounded_rect(gfx, cr.x, cr.y, cr.w, cr.h, opt_h * 0.5, br, 1.0 * s);
        draw_text(gfx, fam, &format!("{pct}%"), 9.8 * s, active, fg, cr, ALIGN_CENTER, ALIGN_CENTER, true);
        regions.push(HitRegion { rect: cr, action: HitAction::SetCenterRatio(pct), cursor: CursorKind::Hand });
        chip_x += chip_w + chip_gap;
    }

    cy + cc_h + 10.0 * s
}