//! El menú que sale de ⋯ o de »: el botón se convierte en él.

use dokka_demo_dropdown_menu::compact;
use dokka_dropdown_menu::{
    DropdownDrop, DropdownRow, DropdownStyle, dropdown_menu, dropdown_menu_bounds,
};
use dokka_scene::{Color, Rect, Shadow};
use dokka_theme::Theme;
use dokka_toolbar::ToolbarHit;
use dokka_web_canvas::{paint_drop, paint_overlay, paint_shadow};
use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::groups;

const SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 60),
    blur: 28.0,
    offset: (0.0, 10.0),
};

/// El menú abierto o cerrándose.
pub(crate) struct Menu {
    /// De qué botón salió.
    pub from: ToolbarHit,
    pub trigger: Rect,
    pub rows: Vec<DropdownRow>,
    pub drop: DropdownDrop,
    pub highlighted: Option<usize>,
}

/// Las acciones de ⋯.
pub(crate) fn actions() -> Vec<DropdownRow> {
    vec![
        DropdownRow::item("Anclar").icon(groups::pin),
        DropdownRow::item("Duplicar").icon(groups::copy),
        DropdownRow::item("Información").icon(groups::info),
        DropdownRow::Separator,
        DropdownRow::item("Eliminar")
            .icon(groups::trash)
            .destructive(),
    ]
}

impl Menu {
    pub(crate) fn open(from: ToolbarHit, trigger: Rect, rows: Vec<DropdownRow>) -> Self {
        let mut drop = DropdownDrop::default();
        drop.set(true);
        Self {
            from,
            trigger,
            rows,
            drop,
            highlighted: None,
        }
    }

    pub(crate) fn bounds(&self, screen: Rect) -> Rect {
        dropdown_menu_bounds(DropdownStyle::Compact, self.trigger, &self.rows, screen)
    }

    pub(crate) fn paint(
        &self,
        ctx: &CanvasRenderingContext2d,
        theme: &Theme,
        screen: Rect,
    ) -> Result<(), JsValue> {
        let area = self.bounds(screen);
        let mut menu = dropdown_menu(
            theme,
            DropdownStyle::Compact,
            area,
            &self.rows,
            self.highlighted,
        );
        if self.drop.is_settled() && self.drop.is_open() {
            paint_shadow(ctx, &menu.panel, &SHADOW)?;
            paint_drop(ctx, &menu.panel)?;
            menu.panel.tint.alpha = 0;
            menu.panel.border.alpha = 0;
            return paint_overlay(ctx, &menu);
        }
        let frame = self.drop.frame(self.trigger, area);
        let nothing = || Ok(());
        compact::paint(ctx, &frame, self.trigger, menu, &SHADOW, nothing, nothing)
    }
}
