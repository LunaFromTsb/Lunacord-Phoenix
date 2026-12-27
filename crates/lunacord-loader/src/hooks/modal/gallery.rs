//! A modal that is pictures to pick from, with a preview of the picked one at the right, as Vencord
//! draws Decor's `ChangeDecorationModal`: 80 px tiles, 8 px apart, in the colours of [`listing`].
//!
//! [`listing`]: super::listing

use super::listing::{
    BOX_EDGE, LINE_TEXT, PANEL, PANEL_EDGE, PICKED, TITLE_TEXT, close, right_only, row, scrolling,
    square, text_of,
};
use super::{ALERT_TEXT, BLURPLE, BODY_ID, MUTED_TEXT, block, body_style, button_block, column};
use super::{SIDE_ID, item_click, text};
use crate::hooks::element::{Builders, Child, intern};
use crate::hooks::style::{Border, Edges, Hsla, Justify, Length, Style};
use crate::ui::modal::{DrawnItem, ModalView, Slot};
use lunacord_core::{ButtonTone, ModalItem, ModalTile};

const HEIGHT: f32 = 680.0;
const PADDING: f32 = 24.0;
const TILE: f32 = 80.0;
const TILE_GAP: f32 = 8.0;
/// Tiles in a row.
const ACROSS: f32 = 6.0;
/// The room at the right of the tiles.
const SCROLL: f32 = 12.0;
const PICTURES: f32 = ACROSS * (TILE + TILE_GAP) - TILE_GAP + SCROLL;
const PREVIEW: f32 = 220.0;
const PANE_GAP: f32 = 24.0;
const WIDTH: f32 = PICTURES + PANE_GAP + PREVIEW + 2.0 * (PADDING + 1.0);
/// The side of the preview's avatar; Discord's decorations are 1.2 times as large.
const AVATAR: f32 = 120.0;
const DECORATION: f32 = AVATAR * 1.2;

/// Whether `view` is such a modal.
pub(super) fn fits(view: &ModalView) -> bool {
    let tiles = |i: &DrawnItem| matches!(i.item, ModalItem::Tiles { .. });
    view.body.iter().any(tiles)
}

/// The panel for a `view` that [`fits`].
///
/// # Safety
/// As [`super::scrim`].
pub(super) unsafe fn panel(builders: &Builders, view: &ModalView) -> Option<Child> {
    let mut parts: Vec<Child> = Vec::new();
    // SAFETY (every call below): forwarded from the caller's contract.
    parts.extend(unsafe { text(builders, &view.title, bold(20.0, TITLE_TEXT)) });

    // The side takes no clicks, so the tiles' numbers start at the first.
    let mut clickable = 0;
    let mut pictures: Vec<Child> = Vec::new();
    for item in &view.body {
        pictures.extend(unsafe { part(builders, view.seq, &item.item, &mut clickable) });
    }
    let mut preview: Vec<Child> = Vec::new();
    for item in &view.side {
        preview.extend(unsafe { part(builders, view.seq, &item.item, &mut clickable) });
    }
    let left = Style {
        width: Some(Length::Px(PICTURES)),
        gap: Some(20.0),
        padding: Some(right_only(SCROLL)),
        ..body_style()
    };
    let right = Style {
        width: Some(Length::Px(PREVIEW)),
        ..body_style()
    };
    // Other pictures (the next page) start at their top; a pick keeps the place.
    let first = view.body.iter().find_map(|i| match &i.item {
        ModalItem::Tiles { title, .. } => intern(&format!("{BODY_ID}-{title}")),
        _ => None,
    });
    let id = first.unwrap_or(BODY_ID);
    let mut panes: Vec<Child> = Vec::new();
    panes.extend(unsafe { scrolling(builders, left, id, &pictures, None) });
    panes.extend(unsafe { scrolling(builders, right, SIDE_ID, &preview, None) });
    let both = Style {
        align: None,
        gap: Some(PANE_GAP),
        grow: Some(1.0),
        shrink: Some(1.0),
        min_height: Some(Length::Px(0.0)),
        ..row(0.0)
    };
    parts.extend(unsafe { block(builders, both, None, &panes) });

    // What leaves the window as it is stands at the left, what ends it at the right.
    let (mut stay, mut end) = (Vec::new(), Vec::new());
    for (n, button) in view.buttons.iter().enumerate() {
        if button.tone != ButtonTone::Corner {
            let stays = button.keep_open && button.tone != ButtonTone::Primary;
            let group = if stays { &mut stay } else { &mut end };
            group.extend(unsafe { button_block(builders, view.seq, n, button) });
        }
    }
    let groups: Vec<Child> = [stay, end]
        .iter()
        .filter_map(|group| unsafe { block(builders, row(8.0), None, group) })
        .collect();
    let foot = Style {
        justify: Some(Justify::SpaceBetween),
        ..row(8.0)
    };
    parts.extend(unsafe { block(builders, foot, None, &groups) });
    for (n, button) in view.buttons.iter().enumerate() {
        if button.tone == ButtonTone::Corner {
            parts.extend(unsafe { close(builders, view.seq, n) });
        }
    }
    let panel = Style {
        width: Some(Length::Px(WIDTH)),
        height: Some(Length::Px(HEIGHT)),
        max_width: Some(Length::Fraction(super::PANEL_MOST)),
        max_height: Some(Length::Fraction(super::PANEL_MAX_HEIGHT)),
        padding: Some(Edges::all(PADDING)),
        background: Some(Hsla::rgb(PANEL, 1.0)),
        border: Some(edge(1.0, PANEL_EDGE)),
        radius: Some(12.0),
        text_color: Some(Hsla::rgb(LINE_TEXT, 1.0)),
        blocks_hits: true,
        ..column(20.0)
    };
    unsafe { block(builders, panel, None, &parts) }
}

fn bold(size: f32, color: u32) -> Style {
    Style {
        text_weight: Some(700.0),
        ..text_of(size, color)
    }
}

fn edge(width: f32, color: u32) -> Border {
    Border {
        width,
        color: Hsla::rgb(color, 1.0),
    }
}

/// One item of either pane.
///
/// # Safety
/// As [`super::scrim`].
unsafe fn part(
    builders: &Builders,
    seq: u64,
    item: &ModalItem,
    clickable: &mut usize,
) -> Option<Child> {
    // SAFETY (every call below): forwarded from the caller's contract.
    match item {
        ModalItem::Text(t) => unsafe { text(builders, t, bold(16.0, TITLE_TEXT)) },
        ModalItem::Muted(t) => unsafe { text(builders, t, text_of(14.0, MUTED_TEXT)) },
        ModalItem::Alert(t) => unsafe { text(builders, t, text_of(14.0, ALERT_TEXT)) },
        ModalItem::Avatar { url, decoration } => unsafe {
            avatar(builders, url, decoration.as_deref())
        },
        ModalItem::Tiles { title, note, tiles } => {
            let mut group: Vec<Child> = Vec::new();
            group.extend(unsafe { text(builders, title, bold(16.0, TITLE_TEXT)) });
            group.extend(unsafe { text(builders, note, text_of(14.0, MUTED_TEXT)) });
            let mut grid: Vec<Child> = Vec::new();
            for tile in tiles {
                let slot = Slot::Item(*clickable);
                *clickable += 1;
                grid.extend(unsafe { one(builders, seq, slot, tile) });
            }
            let wrapped = Style {
                wrap: true,
                ..row(TILE_GAP)
            };
            group.extend(unsafe { block(builders, wrapped, None, &grid) });
            let style = Style {
                shrink: Some(0.0),
                ..column(8.0)
            };
            unsafe { block(builders, style, None, &group) }
        }
        _ => None,
    }
}

/// A tile: its picture, or its label where it has none; framed while it is the picked one.
///
/// # Safety
/// As [`super::scrim`].
unsafe fn one(builders: &Builders, seq: u64, slot: Slot, tile: &ModalTile) -> Option<Child> {
    let side = TILE - 12.0;
    // SAFETY (every call below): forwarded from the caller's contract.
    let picture = tile
        .image
        .as_deref()
        .and_then(|url| unsafe { builders.image(url, side, side) })
        .or_else(|| unsafe { text(builders, &tile.label, text_of(12.0, LINE_TEXT)) });
    let picture: Vec<Child> = picture.into_iter().collect();
    let (width, color) = if tile.selected {
        (2.0, BLURPLE)
    } else {
        (1.0, BOX_EDGE)
    };
    let style = Style {
        background: Some(Hsla::rgb(PICKED, if tile.selected { 1.0 } else { 0.5 })),
        border: Some(edge(width, color)),
        radius: Some(8.0),
        clip: true,
        pointer: true,
        ..square(TILE)
    };
    unsafe { block(builders, style, item_click(seq, Some(slot), "t"), &picture) }
}

/// The avatar with the decoration over it.
///
/// # Safety
/// As [`super::scrim`].
unsafe fn avatar(builders: &Builders, url: &str, decoration: Option<&str>) -> Option<Child> {
    // The client's picture has square corners: a thick ring in the panel's colour, its hole the
    // avatar's circle, covers them. Its outside reaches past the corners (1.42 times the side).
    const RING: f32 = AVATAR * 0.22;
    let at = |inset: f32| Some([Some(inset), None, None, Some(inset)]);
    let ring = Style {
        inset: at(-RING),
        border: Some(edge(RING, PANEL)),
        radius: Some(AVATAR / 2.0 + RING),
        ..square(AVATAR + 2.0 * RING)
    };
    // SAFETY (every call below): forwarded from the caller's contract.
    let mut face: Vec<Child> = Vec::new();
    face.extend(unsafe { builders.image(url, AVATAR, AVATAR) });
    face.extend(unsafe { block(builders, ring, None, &[]) });
    let clipped = Style {
        clip: true,
        ..square(AVATAR)
    };
    let mut layers: Vec<Child> = Vec::new();
    layers.extend(unsafe { block(builders, clipped, None, &face) });
    if let Some(url) = decoration {
        let over = Style {
            inset: at(0.0),
            ..square(DECORATION)
        };
        let worn = unsafe { builders.image(url, DECORATION, DECORATION) };
        layers.extend(worn.and_then(|w| unsafe { block(builders, over, None, &[w]) }));
    }
    let around = unsafe { block(builders, square(DECORATION), None, &layers) }?;
    let middle = Style {
        justify: Some(Justify::Center),
        padding: Some(Edges::xy(0.0, 12.0)),
        ..row(0.0)
    };
    unsafe { block(builders, middle, None, &[around]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hooks::element::stand_in::{BUILDERS, Call, take};
    use crate::ui::modal::Modals;
    use lunacord_core::{Modal, ModalButton};

    fn tiles(title: &str, names: &[&str]) -> ModalItem {
        ModalItem::Tiles {
            title: title.into(),
            note: String::new(),
            tiles: names
                .iter()
                .map(|n| ModalTile {
                    action: format!("pick:{n}"),
                    image: None,
                    label: (*n).into(),
                    selected: *n == "Cat",
                })
                .collect(),
        }
    }

    #[test]
    fn the_tiles_stand_under_their_headings_and_each_click_is_its_own() {
        let modal = Modal::new("m", "Change Decoration")
            .with_side(ModalItem::Avatar {
                url: "https://e.org/me.png".into(),
                decoration: Some("https://e.org/cat.png".into()),
            })
            .with_side(ModalItem::Muted("Picked".into()))
            .with(tiles("Yours", &["None", "Cat"]))
            .with(tiles("Cozy", &["Mug"]))
            .button(ModalButton::new("ok", "Apply").tone(ButtonTone::Primary))
            .button(ModalButton::new("next", "Next").keep_open());
        assert_eq!(modal.item_actions(), ["pick:None", "pick:Cat", "pick:Mug"]);
        let mut modals = Modals::new();
        modals.open("p", modal).unwrap();
        let view = modals.top().unwrap();
        assert!(fits(&view));
        take();
        // SAFETY: the stand-in builders.
        assert!(unsafe { panel(&BUILDERS, &view) }.is_some());
        let texts: Vec<String> = take()
            .iter()
            .filter_map(|c| match c {
                Call::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        let wanted = [
            "Change Decoration",
            "Yours",
            "None",
            "Cat",
            "Cozy",
            "Mug",
            "Picked",
            "Apply",
            "Next",
        ];
        assert_eq!(texts, wanted);
        // The last of the three clicks is the last tile's.
        let key = crate::ui::modal::click_key(view.seq, Slot::Item(2));
        assert!(modals.click(key));
        assert!(format!("{:?}", modals.take_outgoing()).contains("pick:Mug"));
    }

    #[test]
    fn a_plain_modal_or_a_list_does_not_have_this_look() {
        let mut modals = Modals::new();
        modals.open("p", Modal::new("m", "t").text("x")).unwrap();
        assert!(!fits(&modals.top().unwrap()));
    }
}
