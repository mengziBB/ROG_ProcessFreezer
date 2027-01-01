use crate::win32::{
    self, GpBrush, GpFont, GpGraphics, GpLineGradient, GpPath, GpPathGradient, GpPen,
    GpSolidFill, GpStringFormat, PointF, RectF, ARGB,
};

#[inline]
pub const fn argb(a: u8, r: u8, g: u8, b: u8) -> ARGB {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

#[inline]
pub const fn with_alpha(c: ARGB, a: u8) -> ARGB {
    (c & 0x00FF_FFFF) | ((a as u32) << 24)
}

#[inline]
pub const fn alpha_of(c: ARGB) -> u8 {
    ((c >> 24) & 0xFF) as u8
}

// 青春毛玻璃胶囊色板：深空蓝紫底 + 鲜活功能色，1:1 复刻 C# v3
pub struct UiTheme;

impl UiTheme {
    // 背景
    pub const BACKDROP_TOP: ARGB = argb(255, 13, 18, 32);      // #0D1220
    pub const BACKDROP_BOTTOM: ARGB = argb(255, 17, 24, 39);   // #111827
    pub const GLOW_BLUE: ARGB = argb(255, 59, 155, 255);
    pub const GLOW_PURPLE: ARGB = argb(255, 155, 123, 255);
    pub const GLOW_MINT: ARGB = argb(255, 34, 211, 166);

    // 鲜活功能色（双色渐变）
    pub const PRIMARY_TOP: ARGB = argb(255, 59, 155, 255);
    pub const PRIMARY_BOTTOM: ARGB = argb(255, 34, 114, 255);
    pub const PRIMARY_TOP_HOVER: ARGB = argb(255, 84, 172, 255);
    pub const PRIMARY_BOTTOM_HOVER: ARGB = argb(255, 52, 132, 255);
    pub const PRIMARY_TOP_PRESSED: ARGB = argb(255, 46, 132, 230);
    pub const PRIMARY_BOTTOM_PRESSED: ARGB = argb(255, 26, 98, 224);

    pub const FRESH_TOP: ARGB = argb(255, 34, 211, 166);
    pub const FRESH_BOTTOM: ARGB = argb(255, 14, 165, 233);

    pub const WARM_TOP: ARGB = argb(255, 255, 159, 67);
    pub const WARM_BOTTOM: ARGB = argb(255, 255, 107, 107);
    pub const WARM_TOP_HOVER: ARGB = argb(255, 255, 173, 88);
    pub const WARM_BOTTOM_HOVER: ARGB = argb(255, 255, 125, 125);
    pub const WARM_TOP_PRESSED: ARGB = argb(255, 238, 143, 52);
    pub const WARM_BOTTOM_PRESSED: ARGB = argb(255, 236, 92, 92);

    // 文本
    pub const TEXT_PRIMARY: ARGB = argb(255, 248, 250, 255);
    pub const TEXT_SECONDARY: ARGB = argb(255, 169, 183, 208);
    pub const TEXT_TERTIARY: ARGB = argb(255, 107, 122, 150);
    pub const TEXT_INACTIVE_TAB: ARGB = argb(255, 199, 211, 232);
    pub const WHITE: ARGB = argb(255, 255, 255, 255);

    // 深色玻璃胶囊
    pub const GLASS_TOP: ARGB = argb(184, 36, 48, 68);
    pub const GLASS_BOTTOM: ARGB = argb(158, 20, 27, 41);
    pub const GLASS_TOP_HOVER: ARGB = argb(204, 52, 68, 96);
    pub const GLASS_BOTTOM_HOVER: ARGB = argb(182, 32, 42, 62);
    pub const GLASS_TOP_PRESSED: ARGB = argb(176, 28, 38, 54);
    pub const GLASS_BOTTOM_PRESSED: ARGB = argb(160, 15, 21, 33);

    // 非选中表头胶囊
    pub const TAB_IDLE_TOP: ARGB = argb(132, 36, 48, 68);
    pub const TAB_IDLE_BOTTOM: ARGB = argb(106, 20, 27, 41);
    pub const TAB_IDLE_EDGE_TOP: ARGB = argb(44, 255, 255, 255);
    pub const TAB_IDLE_EDGE_BOTTOM: ARGB = argb(12, 255, 255, 255);

    // 1px 渐变高光边
    pub const EDGE_TOP: ARGB = argb(82, 255, 255, 255);
    pub const EDGE_BOTTOM: ARGB = argb(20, 255, 255, 255);
    pub const EDGE_TOP_HOVER: ARGB = argb(128, 255, 255, 255);
    pub const EDGE_BOTTOM_HOVER: ARGB = argb(36, 255, 255, 255);

    pub const SOLID_EDGE_TOP: ARGB = argb(150, 255, 255, 255);
    pub const SOLID_EDGE_BOTTOM: ARGB = argb(30, 255, 255, 255);
    pub const SOLID_EDGE_TOP_HOVER: ARGB = argb(200, 255, 255, 255);
    pub const SOLID_EDGE_BOTTOM_HOVER: ARGB = argb(50, 255, 255, 255);
    pub const SOLID_EDGE_TOP_PRESSED: ARGB = argb(110, 255, 255, 255);
    pub const SOLID_EDGE_BOTTOM_PRESSED: ARGB = argb(24, 255, 255, 255);

    // 选中排序胶囊
    pub const ACTIVE_EDGE_TOP: ARGB = argb(235, 92, 180, 255);
    pub const ACTIVE_EDGE_BOTTOM: ARGB = argb(210, 155, 123, 255);
    pub const ACTIVE_EDGE_TOP_HOVER: ARGB = argb(255, 160, 215, 255);
    pub const ACTIVE_EDGE_BOTTOM_HOVER: ARGB = argb(235, 200, 175, 255);
    pub const ACTIVE_FILL_TOP: ARGB = argb(124, 59, 155, 255);
    pub const ACTIVE_FILL_BOTTOM: ARGB = argb(112, 108, 99, 255);
    pub const ACTIVE_FILL_TOP_HOVER: ARGB = argb(144, 78, 170, 255);
    pub const ACTIVE_FILL_BOTTOM_HOVER: ARGB = argb(130, 122, 112, 255);
    pub const ACTIVE_FILL_TOP_PRESSED: ARGB = argb(112, 48, 140, 242);
    pub const ACTIVE_FILL_BOTTOM_PRESSED: ARGB = argb(104, 94, 86, 244);

    // 内容卡片
    pub const CARD_TOP: ARGB = argb(198, 38, 52, 76);
    pub const CARD_BOTTOM: ARGB = argb(172, 20, 28, 44);
    pub const CARD_TOP_HOVER: ARGB = argb(218, 52, 70, 100);
    pub const CARD_BOTTOM_HOVER: ARGB = argb(194, 28, 38, 58);
    pub const CARD_TOP_PRESSED: ARGB = argb(212, 32, 44, 64);
    pub const CARD_BOTTOM_PRESSED: ARGB = argb(194, 16, 22, 36);
    pub const CARD_EDGE_TOP: ARGB = argb(72, 255, 255, 255);
    pub const CARD_EDGE_BOTTOM: ARGB = argb(18, 255, 255, 255);
    pub const CARD_EDGE_TOP_HOVER: ARGB = argb(128, 150, 210, 255);
    pub const CARD_EDGE_BOTTOM_HOVER: ARGB = argb(42, 255, 255, 255);

    // 冻结状态卡片
    pub const FROZEN_TOP: ARGB = argb(212, 90, 52, 32);
    pub const FROZEN_BOTTOM: ARGB = argb(184, 44, 28, 38);
    pub const FROZEN_TOP_HOVER: ARGB = argb(226, 106, 60, 36);
    pub const FROZEN_BOTTOM_HOVER: ARGB = argb(200, 54, 34, 44);
    pub const FROZEN_TOP_PRESSED: ARGB = argb(204, 80, 46, 30);
    pub const FROZEN_BOTTOM_PRESSED: ARGB = argb(190, 38, 25, 34);
    pub const FROZEN_EDGE_TOP: ARGB = argb(232, 255, 159, 67);
    pub const FROZEN_EDGE_BOTTOM: ARGB = argb(175, 255, 107, 107);
    pub const FROZEN_SUB_TEXT: ARGB = argb(255, 255, 211, 166);
    pub const FROZEN_GPU_TEXT: ARGB = argb(255, 255, 180, 94);
    pub const FROZEN_CPU_TEXT: ARGB = argb(255, 255, 142, 122);

    // 指标与空槽位
    pub const GPU_TEXT: ARGB = argb(255, 46, 230, 184);
    pub const CPU_TEXT: ARGB = argb(255, 56, 189, 248);
    pub const EMPTY_TEXT: ARGB = argb(255, 85, 98, 122);
    pub const EMPTY_CARD_TOP: ARGB = argb(16, 255, 255, 255);
    pub const EMPTY_CARD_BOTTOM: ARGB = argb(8, 255, 255, 255);
    pub const EMPTY_EDGE: ARGB = argb(16, 255, 255, 255);
    pub const SEPARATOR: ARGB = argb(28, 255, 255, 255);
    pub const TOGGLE_TRACK_OFF: ARGB = argb(46, 255, 255, 255);
    pub const TOGGLE_KNOB_OFF: ARGB = argb(255, 190, 205, 225);
}

#[derive(Copy, Clone)]
pub struct CapsuleStyle {
    pub fill_top: ARGB,
    pub fill_bottom: ARGB,
    pub hover_fill_top: ARGB,
    pub hover_fill_bottom: ARGB,
    pub pressed_fill_top: ARGB,
    pub pressed_fill_bottom: ARGB,
    pub edge_top: ARGB,
    pub edge_bottom: ARGB,
    pub hover_edge_top: ARGB,
    pub hover_edge_bottom: ARGB,
    pub pressed_edge_top: ARGB,
    pub pressed_edge_bottom: ARGB,
}

impl CapsuleStyle {
    pub const fn glass() -> Self {
        Self {
            fill_top: UiTheme::GLASS_TOP,
            fill_bottom: UiTheme::GLASS_BOTTOM,
            hover_fill_top: UiTheme::GLASS_TOP_HOVER,
            hover_fill_bottom: UiTheme::GLASS_BOTTOM_HOVER,
            pressed_fill_top: UiTheme::GLASS_TOP_PRESSED,
            pressed_fill_bottom: UiTheme::GLASS_BOTTOM_PRESSED,
            edge_top: UiTheme::EDGE_TOP,
            edge_bottom: UiTheme::EDGE_BOTTOM,
            hover_edge_top: UiTheme::EDGE_TOP_HOVER,
            hover_edge_bottom: UiTheme::EDGE_BOTTOM_HOVER,
            pressed_edge_top: UiTheme::EDGE_TOP_HOVER,
            pressed_edge_bottom: UiTheme::EDGE_BOTTOM_HOVER,
        }
    }

    pub const fn primary() -> Self {
        Self {
            fill_top: UiTheme::PRIMARY_TOP,
            fill_bottom: UiTheme::PRIMARY_BOTTOM,
            hover_fill_top: UiTheme::PRIMARY_TOP_HOVER,
            hover_fill_bottom: UiTheme::PRIMARY_BOTTOM_HOVER,
            pressed_fill_top: UiTheme::PRIMARY_TOP_PRESSED,
            pressed_fill_bottom: UiTheme::PRIMARY_BOTTOM_PRESSED,
            edge_top: UiTheme::SOLID_EDGE_TOP,
            edge_bottom: UiTheme::SOLID_EDGE_BOTTOM,
            hover_edge_top: UiTheme::SOLID_EDGE_TOP_HOVER,
            hover_edge_bottom: UiTheme::SOLID_EDGE_BOTTOM_HOVER,
            pressed_edge_top: UiTheme::SOLID_EDGE_TOP_PRESSED,
            pressed_edge_bottom: UiTheme::SOLID_EDGE_BOTTOM_PRESSED,
        }
    }

    pub const fn warm() -> Self {
        Self {
            fill_top: UiTheme::WARM_TOP,
            fill_bottom: UiTheme::WARM_BOTTOM,
            hover_fill_top: UiTheme::WARM_TOP_HOVER,
            hover_fill_bottom: UiTheme::WARM_BOTTOM_HOVER,
            pressed_fill_top: UiTheme::WARM_TOP_PRESSED,
            pressed_fill_bottom: UiTheme::WARM_BOTTOM_PRESSED,
            edge_top: UiTheme::SOLID_EDGE_TOP,
            edge_bottom: UiTheme::SOLID_EDGE_BOTTOM,
            hover_edge_top: UiTheme::SOLID_EDGE_TOP_HOVER,
            hover_edge_bottom: UiTheme::SOLID_EDGE_BOTTOM_HOVER,
            pressed_edge_top: UiTheme::SOLID_EDGE_TOP_PRESSED,
            pressed_edge_bottom: UiTheme::SOLID_EDGE_BOTTOM_PRESSED,
        }
    }

    pub const fn active_tab() -> Self {
        Self {
            fill_top: UiTheme::ACTIVE_FILL_TOP,
            fill_bottom: UiTheme::ACTIVE_FILL_BOTTOM,
            hover_fill_top: UiTheme::ACTIVE_FILL_TOP_HOVER,
            hover_fill_bottom: UiTheme::ACTIVE_FILL_BOTTOM_HOVER,
            pressed_fill_top: UiTheme::ACTIVE_FILL_TOP_PRESSED,
            pressed_fill_bottom: UiTheme::ACTIVE_FILL_BOTTOM_PRESSED,
            edge_top: UiTheme::ACTIVE_EDGE_TOP,
            edge_bottom: UiTheme::ACTIVE_EDGE_BOTTOM,
            hover_edge_top: UiTheme::ACTIVE_EDGE_TOP_HOVER,
            hover_edge_bottom: UiTheme::ACTIVE_EDGE_BOTTOM_HOVER,
            pressed_edge_top: UiTheme::ACTIVE_EDGE_TOP,
            pressed_edge_bottom: UiTheme::ACTIVE_EDGE_BOTTOM,
        }
    }

    pub const fn idle_tab() -> Self {
        Self {
            fill_top: UiTheme::TAB_IDLE_TOP,
            fill_bottom: UiTheme::TAB_IDLE_BOTTOM,
            hover_fill_top: UiTheme::GLASS_TOP_HOVER,
            hover_fill_bottom: UiTheme::GLASS_BOTTOM_HOVER,
            pressed_fill_top: UiTheme::GLASS_TOP_PRESSED,
            pressed_fill_bottom: UiTheme::GLASS_BOTTOM_PRESSED,
            edge_top: UiTheme::TAB_IDLE_EDGE_TOP,
            edge_bottom: UiTheme::TAB_IDLE_EDGE_BOTTOM,
            hover_edge_top: UiTheme::EDGE_TOP_HOVER,
            hover_edge_bottom: UiTheme::EDGE_BOTTOM_HOVER,
            pressed_edge_top: UiTheme::EDGE_TOP_HOVER,
            pressed_edge_bottom: UiTheme::EDGE_BOTTOM_HOVER,
        }
    }

    pub fn resolve(self, hovered: bool, pressed: bool) -> (ARGB, ARGB, ARGB, ARGB) {
        if pressed {
            (
                self.pressed_fill_top,
                self.pressed_fill_bottom,
                self.pressed_edge_top,
                self.pressed_edge_bottom,
            )
        } else if hovered {
            (
                self.hover_fill_top,
                self.hover_fill_bottom,
                self.hover_edge_top,
                self.hover_edge_bottom,
            )
        } else {
            (self.fill_top, self.fill_bottom, self.edge_top, self.edge_bottom)
        }
    }
}

pub unsafe fn create_rounded_path(rect: RectF, radius: f32) -> *mut GpPath {
    let mut path: *mut GpPath = std::ptr::null_mut();
    win32::GdipCreatePath(win32::FillModeAlternate, &mut path);
    if path.is_null() {
        return path;
    }
    if radius <= 0.0 || rect.width <= 0.0 || rect.height <= 0.0 {
        win32::GdipAddPathRectangle(path, rect.x, rect.y, rect.width, rect.height);
        return path;
    }
    let d = (radius * 2.0).min(rect.width).min(rect.height);
    win32::GdipAddPathArc(path, rect.x, rect.y, d, d, 180.0, 90.0);
    win32::GdipAddPathArc(path, rect.x + rect.width - d, rect.y, d, d, 270.0, 90.0);
    win32::GdipAddPathArc(path, rect.x + rect.width - d, rect.y + rect.height - d, d, d, 0.0, 90.0);
    win32::GdipAddPathArc(path, rect.x, rect.y + rect.height - d, d, d, 90.0, 90.0);
    win32::GdipClosePathFigure(path);
    path
}

pub unsafe fn draw_rounded_card(
    g: *mut GpGraphics,
    rect: RectF,
    radius: f32,
    fill_top: ARGB,
    fill_bottom: ARGB,
    edge_top: ARGB,
    edge_bottom: ARGB,
    draw_highlight: bool,
) {
    let path = create_rounded_path(rect, radius);
    if path.is_null() {
        return;
    }

    let grad_rect = RectF {
        x: rect.x,
        y: rect.y,
        width: rect.width.max(1.0),
        height: rect.height.max(1.0) + 1.0,
    };

    let mut fill_brush: *mut GpLineGradient = std::ptr::null_mut();
    win32::GdipCreateLineBrushFromRect(
        &grad_rect,
        fill_top,
        fill_bottom,
        win32::LinearGradientModeVertical,
        win32::WrapModeTileFlipXY,
        &mut fill_brush,
    );
    if !fill_brush.is_null() {
        win32::GdipFillPath(g, fill_brush as *mut GpBrush, path);
        win32::GdipDeleteBrush(fill_brush as *mut GpBrush);
    }

    let mut edge_brush: *mut GpLineGradient = std::ptr::null_mut();
    win32::GdipCreateLineBrushFromRect(
        &grad_rect,
        edge_top,
        edge_bottom,
        win32::LinearGradientModeVertical,
        win32::WrapModeTileFlipXY,
        &mut edge_brush,
    );
    if !edge_brush.is_null() {
        let mut pen: *mut GpPen = std::ptr::null_mut();
        win32::GdipCreatePen2(edge_brush as *mut GpBrush, 1.25, win32::UnitPixel, &mut pen);
        if !pen.is_null() {
            win32::GdipSetPenMode(pen, win32::PenAlignmentCenter);
            win32::GdipDrawPath(g, pen, path);
            win32::GdipDeletePen(pen);
        }
        win32::GdipDeleteBrush(edge_brush as *mut GpBrush);
    }

    if draw_highlight && alpha_of(edge_top) > 30 {
        let inset = if radius > 100.0 {
            rect.height / 2.0
        } else {
            radius
        };
        let x1 = rect.x + inset + 2.0;
        let x2 = rect.x + rect.width - inset - 2.0;
        if x2 - x1 >= 4.0 {
            let a = (alpha_of(edge_top) as u16 + 20).min(255) as u8;
            let mut pen: *mut GpPen = std::ptr::null_mut();
            win32::GdipCreatePen1(argb(a, 255, 255, 255), 1.0, win32::UnitPixel, &mut pen);
            if !pen.is_null() {
                win32::GdipDrawLine(g, pen, x1, rect.y + 1.0, x2, rect.y + 1.0);
                win32::GdipDeletePen(pen);
            }
        }
    }

    win32::GdipDeletePath(path);
}

pub unsafe fn draw_glow(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, color: ARGB, center_alpha: u8) {
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let mut path: *mut GpPath = std::ptr::null_mut();
    win32::GdipCreatePath(win32::FillModeAlternate, &mut path);
    if path.is_null() {
        return;
    }
    win32::GdipAddPathEllipse(path, x, y, w, h);

    let mut brush: *mut GpPathGradient = std::ptr::null_mut();
    win32::GdipCreatePathGradientFromPath(path, &mut brush);
    if !brush.is_null() {
        let center_c = with_alpha(color, center_alpha);
        let surround_c = with_alpha(color, 0);
        let mut count: i32 = 1;
        let pt = PointF {
            x: x + w / 2.0,
            y: y + h / 2.0,
        };
        win32::GdipSetPathGradientCenterColor(brush, center_c);
        win32::GdipSetPathGradientSurroundColorsWithCount(brush, &surround_c, &mut count);
        win32::GdipSetPathGradientCenterPoint(brush, &pt);
        win32::GdipFillPath(g, brush as *mut GpBrush, path);
        win32::GdipDeleteBrush(brush as *mut GpBrush);
    }

    win32::GdipDeletePath(path);
}

pub unsafe fn draw_text(
    g: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    rect: RectF,
    color: ARGB,
    h_align: i32,
    v_align: i32,
    shadow: bool,
) {
    if text.is_empty() || font.is_null() {
        return;
    }
    let mut fmt: *mut GpStringFormat = std::ptr::null_mut();
    win32::GdipCreateStringFormat(0, 0, &mut fmt);
    if fmt.is_null() {
        return;
    }
    win32::GdipSetStringFormatAlign(fmt, h_align);
    win32::GdipSetStringFormatLineAlign(fmt, v_align);
    win32::GdipSetStringFormatTrimming(fmt, win32::StringTrimmingEllipsisCharacter);
    win32::GdipSetStringFormatFlags(fmt, win32::StringFormatFlagsNoWrap);

    let wide = win32::to_wide(text);
    let len = (wide.len().saturating_sub(1)) as i32;

    if shadow {
        let mut sb: *mut GpSolidFill = std::ptr::null_mut();
        win32::GdipCreateSolidFill(argb(85, 0, 0, 0), &mut sb);
        if !sb.is_null() {
            let sr = RectF {
                x: rect.x,
                y: rect.y + 1.0,
                width: rect.width,
                height: rect.height,
            };
            win32::GdipDrawString(g, wide.as_ptr(), len, font, &sr, fmt, sb as *const GpBrush);
            win32::GdipDeleteBrush(sb as *mut GpBrush);
        }
    }

    let mut brush: *mut GpSolidFill = std::ptr::null_mut();
    win32::GdipCreateSolidFill(color, &mut brush);
    if !brush.is_null() {
        win32::GdipDrawString(g, wide.as_ptr(), len, font, &rect, fmt, brush as *const GpBrush);
        win32::GdipDeleteBrush(brush as *mut GpBrush);
    }

    win32::GdipDeleteStringFormat(fmt);
}

pub unsafe fn draw_backdrop(g: *mut GpGraphics, w: f32, h: f32) {
    let rect = RectF {
        x: 0.0,
        y: 0.0,
        width: w.max(1.0),
        height: h.max(1.0) + 1.0,
    };
    let mut bg: *mut GpLineGradient = std::ptr::null_mut();
    win32::GdipCreateLineBrushFromRect(
        &rect,
        UiTheme::BACKDROP_TOP,
        UiTheme::BACKDROP_BOTTOM,
        win32::LinearGradientModeVertical,
        win32::WrapModeTileFlipXY,
        &mut bg,
    );
    if !bg.is_null() {
        win32::GdipFillRectangle(g, bg as *mut GpBrush, 0.0, 0.0, w, h);
        win32::GdipDeleteBrush(bg as *mut GpBrush);
    }
    draw_glow(g, -w / 4.0, -h / 6.0, w, h / 2.0 + 40.0, UiTheme::GLOW_BLUE, 105);
    draw_glow(g, w / 2.0, h / 3.0, w * 0.8, h * 0.62, UiTheme::GLOW_PURPLE, 88);
    draw_glow(g, -w / 3.0, h * 0.62, w * 0.8, h / 2.0, UiTheme::GLOW_MINT, 46);
}

pub unsafe fn draw_text_fmt(
    g: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    fmt: *mut GpStringFormat,
    rect: RectF,
    color: ARGB,
    shadow: bool,
) {
    if text.is_empty() || font.is_null() || fmt.is_null() {
        return;
    }
    let wide = win32::to_wide(text);
    let len = (wide.len().saturating_sub(1)) as i32;

    if shadow {
        let mut sb: *mut GpSolidFill = std::ptr::null_mut();
        win32::GdipCreateSolidFill(argb(85, 0, 0, 0), &mut sb);
        if !sb.is_null() {
            let sr = RectF {
                x: rect.x,
                y: rect.y + 1.0,
                width: rect.width,
                height: rect.height,
            };
            win32::GdipDrawString(g, wide.as_ptr(), len, font, &sr, fmt, sb as *const GpBrush);
            win32::GdipDeleteBrush(sb as *mut GpBrush);
        }
    }

    let mut brush: *mut GpSolidFill = std::ptr::null_mut();
    win32::GdipCreateSolidFill(color, &mut brush);
    if !brush.is_null() {
        win32::GdipDrawString(g, wide.as_ptr(), len, font, &rect, fmt, brush as *const GpBrush);
        win32::GdipDeleteBrush(brush as *mut GpBrush);
    }
}
