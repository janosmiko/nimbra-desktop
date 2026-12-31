//! A reply's From, To, Cc and Bcc folded into one row that names who it goes to, so the
//! message has the room. A press on the row or its arrow opens the fields, and so does the
//! keyboard on its way to one of them.

use super::composer::{Composer, Field};
use super::*;

impl Nimbra {
    /// Folds a reply's address fields into one row, with the keyboard in the message. What
    /// was typed in them becomes pills first, so the row names everyone.
    pub(super) fn fold_recipients(&mut self, cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        for field in [Field::To, Field::Cc, Field::Bcc] {
            composer.chipify(field, true, cx);
        }
        composer.suggest = None;
        // To nobody, the row would have no one to name.
        if composer.chips[0].is_empty() {
            return self.focus_field(Field::To, None, cx);
        }
        composer.folded = true;
        self.focus_field(Field::Line(0), None, cx)
    }
}

/// The row that stands in for the fields: who is in To, Cc and Bcc, and how many in all, as
/// a narrow pane cuts the addresses short.
pub(super) fn folded_recipients(
    t: &Theme,
    composer: &Composer,
    label_width: f32,
    cx: &Context<Nimbra>,
) -> AnyElement {
    let fields: Vec<(SharedString, String)> = [
        (Field::To, t!("compose-to")),
        (Field::Cc, t!("compose-cc")),
        (Field::Bcc, t!("compose-bcc")),
    ]
    .into_iter()
    .map(|(field, label)| (label, composer.recipients(field, cx)))
    .filter(|(_, people)| !people.is_empty())
    .collect();
    let count: usize = composer.chips.iter().map(Vec::len).sum();
    let spoken = fields
        .iter()
        .map(|(label, people)| format!("{label}: {people}"))
        .collect::<Vec<_>>()
        .join("; ");
    let hover = t.hover;
    let this = cx.weak_entity();
    div()
        .id("compose-recipients")
        .debug_selector(|| "compose-recipients".into())
        .accessibility_id("compose-recipients")
        .a11y_button(spoken)
        .aria_expanded(false)
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, _, cx| {
            this.update(cx, |this, cx| this.focus_field(Field::To, None, cx))
                .ok();
        })
        .flex()
        .min_w(dp(0.))
        .items_center()
        .gap(dp(12.))
        .py(dp(3.))
        .rounded(dp(7.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .children(fields.into_iter().enumerate().map(|(i, (label, people))| {
            div()
                .flex()
                .min_w(dp(0.))
                .gap(dp(if i == 0 { 12. } else { 6. }))
                .child(
                    div()
                        .flex_none()
                        .when(i == 0, |d| d.w(dp(label_width)))
                        .text_color(t.text3)
                        .child(label),
                )
                .child(
                    div()
                        .min_w(dp(0.))
                        .truncate()
                        .text_size(dp(14.))
                        .text_color(t.text2)
                        .child(people),
                )
        }))
        .when(count > 1, |d| {
            d.child(
                div()
                    .flex_none()
                    .px(dp(6.))
                    .rounded_full()
                    .border_1()
                    .border_color(t.border)
                    .text_size(dp(12.))
                    .text_color(t.text3)
                    .child(count.to_string()),
            )
        })
        // On press, as the header's buttons: it is also where the card is dragged from.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.focus_field(Field::To, None, cx)
            }),
        )
        .into_any_element()
}

/// The arrow that opens a reply's address fields, or folds them again.
pub(super) fn fold_toggle(t: &Theme, folded: bool, cx: &Context<Nimbra>) -> AnyElement {
    let toggle = move |this: &mut Nimbra, cx: &mut Context<Nimbra>| {
        if folded {
            this.focus_field(Field::To, None, cx)
        } else {
            this.fold_recipients(cx)
        }
    };
    let label = if folded {
        t!("compose-show-addresses")
    } else {
        t!("compose-hide-addresses")
    };
    let this = cx.weak_entity();
    icon_button(t, if folded { "down" } else { "up" })
        .id("compose-fold")
        .debug_selector(|| "compose-fold".into())
        .press(t)
        .role(gpui::Role::Button)
        .labelled_tip(t.dark, label, "")
        .aria_expanded(!folded)
        .on_a11y_action(gpui::AccessibleAction::Click, move |_, _, cx| {
            this.update(cx, |this, cx| toggle(this, cx)).ok();
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                toggle(this, cx)
            }),
        )
        .into_any_element()
}
