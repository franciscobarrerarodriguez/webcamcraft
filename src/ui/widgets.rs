use egui::{RichText, Ui};

pub(crate) fn section(ui: &mut Ui, title: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(title.to_uppercase()).small().strong().weak());
    ui.add_space(2.0);
}

pub(crate) fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    current: Option<T>,
    options: &[(T, &str)],
) -> Option<T> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for &(option, label) in options {
            if ui
                .selectable_label(current == Some(option), label)
                .clicked()
            {
                clicked = Some(option);
            }
        }
    });
    clicked
}
