// winview-app/src/gui/style.rs

use eframe::egui;

/// Exact design tokens for the light theme matching the reference.
pub const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(244, 245, 247);
pub const SIDEBAR: egui::Color32 = egui::Color32::from_rgb(234, 238, 243);
pub const SURFACE: egui::Color32 = egui::Color32::WHITE;
pub const BORDER: egui::Color32 = egui::Color32::from_rgb(220, 225, 232);
pub const TEXT: egui::Color32 = egui::Color32::from_rgb(23, 32, 51);
pub const SECONDARY: egui::Color32 = egui::Color32::from_rgb(100, 116, 139);
pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(37, 99, 235);
pub const SELECTED: egui::Color32 = egui::Color32::from_rgb(214, 229, 251);
pub const SELECTED_TEXT: egui::Color32 = egui::Color32::from_rgb(23, 74, 155);
pub const SUCCESS: egui::Color32 = egui::Color32::from_rgb(20, 125, 85);
pub const WARNING: egui::Color32 = egui::Color32::from_rgb(200, 140, 0);

pub const NAV_WIDTH: f32 = 190.0;
pub const NAV_HEIGHT: f32 = 40.0;
pub const CONTENT_PADDING: i8 = 22;
pub const CARD_GAP: f32 = 14.0;
pub const CARD_RADIUS: u8 = 8;
pub const BUTTON_HEIGHT: f32 = 34.0;
pub const SIDEBAR_BREAKPOINT: f32 = 760.0;

/// Dark theme palette — distinct from light theme.
pub const DARK_BACKGROUND: egui::Color32 = egui::Color32::from_rgb(17, 24, 39);
pub const DARK_SIDEBAR: egui::Color32 = egui::Color32::from_rgb(30, 41, 59);
pub const DARK_SURFACE: egui::Color32 = egui::Color32::from_rgb(30, 41, 59);
pub const DARK_BORDER: egui::Color32 = egui::Color32::from_rgb(51, 65, 85);
pub const DARK_TEXT: egui::Color32 = egui::Color32::from_rgb(241, 245, 249);
pub const DARK_SECONDARY: egui::Color32 = egui::Color32::from_rgb(148, 163, 184);
pub const DARK_ACCENT: egui::Color32 = egui::Color32::from_rgb(96, 165, 250);
pub const DARK_SELECTED: egui::Color32 = egui::Color32::from_rgb(30, 58, 138);
pub const DARK_SELECTED_TEXT: egui::Color32 = egui::Color32::from_rgb(191, 219, 254);
pub const DARK_SUCCESS: egui::Color32 = egui::Color32::from_rgb(34, 197, 94);
pub const DARK_WARNING: egui::Color32 = egui::Color32::from_rgb(250, 204, 21);

/// Configure the global egui style for both themes using exact design tokens.
pub fn configure_style(ctx: &egui::Context) {
    // Light theme
    let mut light_style = (*ctx.style_of(egui::Theme::Light)).clone();
    apply_theme_tokens(&mut light_style, false);
    ctx.set_style_of(egui::Theme::Light, light_style);

    // Dark theme
    let mut dark_style = (*ctx.style_of(egui::Theme::Dark)).clone();
    apply_theme_tokens(&mut dark_style, true);
    ctx.set_style_of(egui::Theme::Dark, dark_style);
}

fn apply_theme_tokens(style: &mut egui::Style, is_dark: bool) {
    // Typography - exact sizes from design spec
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(24.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(13.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::new(13.0, egui::FontFamily::Monospace),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(13.0, egui::FontFamily::Proportional),
    );

    // Spacing
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(CONTENT_PADDING);
    style.spacing.button_padding = egui::vec2(16.0, 8.0);
    style.spacing.indent = 16.0;
    style.spacing.interact_size = egui::vec2(100.0, BUTTON_HEIGHT);

    // Corner radius
    let radius = CARD_RADIUS as f32;
    style.visuals.window_corner_radius = radius.into();
    style.visuals.menu_corner_radius = radius.into();

    if is_dark {
        style.visuals.panel_fill = DARK_BACKGROUND;
        style.visuals.extreme_bg_color = DARK_SURFACE;
        style.visuals.window_fill = DARK_SURFACE;
        style.visuals.faint_bg_color = DARK_SIDEBAR;
        style.visuals.window_stroke = egui::Stroke::new(1.0, DARK_BORDER);
        style.visuals.override_text_color = Some(DARK_TEXT);
    } else {
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.extreme_bg_color = SURFACE;
        style.visuals.window_fill = SURFACE;
        style.visuals.faint_bg_color = SIDEBAR;
        style.visuals.window_stroke = egui::Stroke::new(1.0, BORDER);
        style.visuals.override_text_color = Some(TEXT);
    }
}

/// Semantic color helpers derived from the active theme.
pub struct ThemeColors {
    pub background: egui::Color32,
    pub surface: egui::Color32,
    pub border: egui::Color32,
    pub text: egui::Color32,
    pub text_secondary: egui::Color32,
    pub secondary: egui::Color32,
    pub accent: egui::Color32,
    pub selected: egui::Color32,
    pub selected_text: egui::Color32,
    pub success: egui::Color32,
    pub warning: egui::Color32,
}

impl ThemeColors {
    pub fn from_style(style: &egui::Style) -> Self {
        let is_dark = style.visuals.dark_mode;

        if is_dark {
            Self {
                background: DARK_BACKGROUND,
                surface: DARK_SURFACE,
                border: DARK_BORDER,
                text: DARK_TEXT,
                text_secondary: DARK_SECONDARY,
                secondary: DARK_SECONDARY,
                accent: DARK_ACCENT,
                selected: DARK_SELECTED,
                selected_text: DARK_SELECTED_TEXT,
                success: DARK_SUCCESS,
                warning: DARK_WARNING,
            }
        } else {
            Self {
                background: BACKGROUND,
                surface: SURFACE,
                border: BORDER,
                text: TEXT,
                text_secondary: SECONDARY,
                secondary: SECONDARY,
                accent: ACCENT,
                selected: SELECTED,
                selected_text: SELECTED_TEXT,
                success: SUCCESS,
                warning: WARNING,
            }
        }
    }
}

/// Reusable presentation helpers.
pub mod helpers {
    use super::*;

    /// Render a metric card with title, value, and value color/size.
    /// Matches the exact reference design: left-aligned, fixed height, equal width.
    pub fn metric_card(
        ui: &mut egui::Ui,
        outer_width: f32,
        title: &str,
        value: &str,
        value_color: egui::Color32,
        value_size: f32,
    ) {
        let colors = ThemeColors::from_style(ui.style());

        egui::Frame::new()
            .fill(colors.surface)
            .stroke(egui::Stroke::new(1.0, colors.border))
            .corner_radius(CARD_RADIUS as f32)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_width((outer_width - 26.0).max(1.0));
                ui.set_min_height(52.0);

                ui.label(
                    egui::RichText::new(title)
                        .size(12.0)
                        .color(colors.secondary),
                );

                ui.add_space(4.0);

                ui.label(
                    egui::RichText::new(value)
                        .size(value_size)
                        .strong()
                        .color(value_color),
                );
            });
    }

    /// Render a section card with white surface, border, and rounded corners.
    pub fn section_card<R>(
        ui: &mut egui::Ui,
        contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let colors = ThemeColors::from_style(ui.style());
        let width = ui.available_width();

        egui::Frame::new()
            .fill(colors.surface)
            .stroke(egui::Stroke::new(1.0, colors.border))
            .corner_radius(8.0)
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width((width - 30.0).max(1.0));
                contents(ui)
            })
    }

    /// Render a page header with title and subtitle.
    pub fn page_header(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        let colors = ThemeColors::from_style(ui.style());
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(title)
                    .size(24.0)
                    .strong()
                    .color(colors.text),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(subtitle)
                    .size(12.0)
                    .color(colors.secondary),
            );
        });
    }

    /// Primary button: solid blue, white text.
    pub fn primary_button(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
        let colors = ThemeColors::from_style(ui.style());
        ui.add_enabled(
            enabled,
            egui::Button::new(
                egui::RichText::new(text)
                    .size(13.0)
                    .color(egui::Color32::WHITE),
            )
            .fill(colors.accent)
            .stroke(egui::Stroke::NONE)
            .corner_radius(6.0)
            .min_size(egui::vec2(112.0, BUTTON_HEIGHT)),
        )
    }

    /// Secondary button: white surface, border, primary text.
    pub fn secondary_button(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
        let colors = ThemeColors::from_style(ui.style());
        ui.add_enabled(
            enabled,
            egui::Button::new(egui::RichText::new(text).size(13.0).color(colors.text))
                .fill(colors.surface)
                .stroke(egui::Stroke::new(1.0, colors.border))
                .corner_radius(6.0)
                .min_size(egui::vec2(102.0, BUTTON_HEIGHT)),
        )
    }

    /// Render a navigation row with exact reference styling.
    /// Selected: pale blue background + thin blue left indicator.
    /// Hover: subtle gray-blue background.
    /// Includes focus indicator for keyboard accessibility.
    pub fn navigation_row(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
        let colors = ThemeColors::from_style(ui.style());

        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), NAV_HEIGHT),
            egui::Sense::click(),
        );

        // Keyboard focus handling
        if response.has_focus() {
            ui.ctx().memory_mut(|m| m.request_focus(response.id));
        }

        let painter = ui.painter_at(rect);

        if selected {
            painter.rect_filled(rect, 7.0, colors.selected);

            let indicator = egui::Rect::from_min_size(
                rect.left_top() + egui::vec2(0.0, 9.0),
                egui::vec2(3.0, 22.0),
            );

            painter.rect_filled(indicator, 1.5, colors.accent);
        } else if response.hovered() {
            painter.rect_filled(rect, 7.0, egui::Color32::from_rgb(223, 230, 239));
        }

        // Focus ring for keyboard navigation
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand(2.0),
                7.0,
                egui::Stroke::new(2.0, colors.accent),
                egui::StrokeKind::Outside,
            );
        }

        // Draw simple outline icon (16-18pt) in reserved space left of label
        draw_nav_icon(&painter, rect, label, selected, &colors);

        painter.text(
            egui::pos2(rect.left() + 36.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            if selected {
                colors.selected_text
            } else {
                colors.text
            },
        );

        response
    }

    fn draw_nav_icon(
        painter: &egui::Painter,
        rect: egui::Rect,
        label: &str,
        selected: bool,
        colors: &ThemeColors,
    ) {
        let icon_color = if selected {
            colors.selected_text
        } else {
            colors.secondary
        };
        let icon_rect = egui::Rect::from_min_size(
            rect.left_top() + egui::vec2(8.0, 11.0),
            egui::vec2(18.0, 18.0),
        );

        match label {
            "Overview" => {
                // Four small squares in a 2x2 grid
                let sq_size = 6.0;
                let gap = 2.0;
                for row in 0..2 {
                    for col in 0..2 {
                        let sq_rect = egui::Rect::from_min_size(
                            icon_rect.min
                                + egui::vec2(
                                    col as f32 * (sq_size + gap),
                                    row as f32 * (sq_size + gap),
                                ),
                            egui::vec2(sq_size, sq_size),
                        );
                        painter.rect_stroke(
                            sq_rect,
                            1.0,
                            egui::Stroke::new(1.5, icon_color),
                            egui::StrokeKind::Outside,
                        );
                    }
                }
            }
            "Folder types" => {
                // Folder outline
                let folder_rect = egui::Rect::from_min_size(
                    icon_rect.min + egui::vec2(1.0, 3.0),
                    egui::vec2(14.0, 12.0),
                );
                // Tab
                let tab_rect = egui::Rect::from_min_size(
                    folder_rect.min + egui::vec2(0.0, -3.0),
                    egui::vec2(6.0, 3.0),
                );
                painter.rect_stroke(
                    egui::Rect::from_min_max(folder_rect.min, folder_rect.max),
                    1.0,
                    egui::Stroke::new(1.5, icon_color),
                    egui::StrokeKind::Outside,
                );
                painter.rect_stroke(
                    tab_rect,
                    0.5,
                    egui::Stroke::new(1.5, icon_color),
                    egui::StrokeKind::Outside,
                );
            }
            "Advanced settings" => {
                // Horizontal slider lines
                for i in 0..3 {
                    let y = icon_rect.min.y + 3.0 + i as f32 * 5.0;
                    painter.line_segment(
                        [
                            egui::pos2(icon_rect.min.x + 1.0, y),
                            egui::pos2(icon_rect.max.x - 1.0, y),
                        ],
                        egui::Stroke::new(1.5, icon_color),
                    );
                    // Slider handle
                    painter.circle_filled(
                        egui::pos2(icon_rect.min.x + 3.0 + i as f32 * 3.5, y),
                        2.5,
                        icon_color,
                    );
                }
            }
            "Registry browser" => {
                // Small hierarchical tree
                painter.circle_filled(
                    egui::pos2(icon_rect.center().x, icon_rect.min.y + 2.0),
                    2.0,
                    icon_color,
                );
                painter.line_segment(
                    [
                        egui::pos2(icon_rect.center().x, icon_rect.min.y + 4.0),
                        egui::pos2(icon_rect.center().x, icon_rect.min.y + 10.0),
                    ],
                    egui::Stroke::new(1.0, icon_color),
                );
                painter.circle_filled(
                    egui::pos2(icon_rect.center().x - 5.0, icon_rect.min.y + 10.0),
                    2.0,
                    icon_color,
                );
                painter.circle_filled(
                    egui::pos2(icon_rect.center().x + 5.0, icon_rect.min.y + 10.0),
                    2.0,
                    icon_color,
                );
            }
            _ => {}
        }
    }

    /// Compact navigation item for narrow widths.
    pub fn nav_item_small(ui: &mut egui::Ui, selected: bool, label: &str) -> egui::Response {
        let colors = ThemeColors::from_style(ui.style());
        let response = ui.allocate_response(
            egui::vec2(ui.available_width().min(140.0), 32.0),
            egui::Sense::click(),
        );

        let bg = if selected {
            colors.selected
        } else if response.hovered() {
            egui::Color32::from_rgb(223, 230, 239)
        } else {
            egui::Color32::TRANSPARENT
        };

        if bg != egui::Color32::TRANSPARENT {
            ui.painter().rect_filled(response.rect, 4.0, bg);
        }

        if selected {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    response.rect.left_top() + egui::vec2(0.0, 6.0),
                    egui::vec2(2.0, 20.0),
                ),
                1.0,
                colors.accent,
            );
        }

        let text_pos = response.rect.center();
        ui.painter().text(
            text_pos,
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::new(13.0, egui::FontFamily::Proportional),
            if selected {
                colors.selected_text
            } else {
                colors.text
            },
        );

        response
    }

    /// Render a section heading with consistent styling (15pt bold).
    pub fn section_heading(ui: &mut egui::Ui, text: &str) {
        let colors = ThemeColors::from_style(ui.style());
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(text)
                .size(15.0)
                .strong()
                .color(colors.text),
        );
        ui.add_space(8.0);
    }

    /// Render a status badge with color coding.
    pub fn status_badge(ui: &mut egui::Ui, text: &str, kind: StatusKind) {
        let colors = ThemeColors::from_style(ui.style());
        let (bg, fg) = match kind {
            StatusKind::Success => (colors.success.gamma_multiply(0.15), colors.success),
            StatusKind::Warning => (colors.warning.gamma_multiply(0.15), colors.warning),
            StatusKind::Info => (colors.accent.gamma_multiply(0.15), colors.accent),
            StatusKind::Neutral => (colors.border.gamma_multiply(0.15), colors.text_secondary),
        };

        egui::Frame::new()
            .fill(bg)
            .corner_radius(egui::CornerRadius::same(4))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.label(egui::RichText::new(text).size(12.0).strong().color(fg));
            });
    }
}

/// Width breakpoints for responsive layout.
pub const FOLDER_LIST_WIDTH: f32 = 320.0;
pub const FOLDER_LIST_MIN_WIDTH: f32 = 280.0;
pub const FOLDER_LIST_MAX_WIDTH: f32 = 340.0;
pub const WIDE_WINDOW_THRESHOLD: f32 = 900.0;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum StatusKind {
    Success,
    Warning,
    Info,
    Neutral,
}
