use crate::components::ui::*;
use leptos::{html, prelude::*};

pub fn examples() -> impl IntoView {
    let open = RwSignal::new(false);
    let notified = RwSignal::new(String::new());
    let notify = move |value: String| notified.set(value);
    let pinned = RwSignal::new(false);
    let navigation = accordion::accordion().child((
        accordion::accordion_item("shipping").child((
            accordion::accordion_trigger().child("Shipping"),
            accordion::accordion_content().child("Delivery takes two days."),
        )),
        accordion::accordion_item("returns").child((
            accordion::accordion_trigger().child("Returns"),
            accordion::accordion_content().child("Returns are free."),
        )),
    ));
    let controls = (
        checkbox::checkbox().child("Notify me"),
        switch::switch().child("Airplane mode"),
        radio_group::radio_group()
            .label("Delivery")
            .name("delivery")
            .child((
                radio_group::radio_group_item("standard").child("Standard"),
                radio_group::radio_group_item("express").child("Express"),
            )),
        toggle::toggle().child("Bold"),
        toggle_group::toggle_group().child((
            toggle_group::toggle_group_item("left").child("Left align"),
            toggle_group::toggle_group_item("right").child("Right align"),
        )),
        tabs::tabs("settings", "Settings").items([
            tabs::tab("account", "Account").child("Account preferences"),
            tabs::tab("billing", "Billing").child("Billing preferences"),
        ]),
        input_otp::input_otp("Verification code").length(4).render(),
    );
    let overlays = (
        dialog::dialog_trigger(open).child("Edit profile"),
        dialog::dialog(open, "Profile").child((
            dialog::dialog_title().child("Profile"),
            dialog::dialog_close(open).child("Done"),
        )),
        dropdown_menu::dropdown_menu("Actions").child((
            dropdown_menu::dropdown_menu_item("rename")
                .on_action(move || notify("Renamed".into()))
                .child("Rename"),
            dropdown_menu::dropdown_menu_checkbox_item("pinned", pinned).child("Pinned"),
            dropdown_menu::dropdown_menu_sub("export", "Export").child(
                dropdown_menu::dropdown_menu_item("csv")
                    .on_action(move || notify("CSV".into()))
                    .child("CSV file"),
            ),
        )),
        popover::popover("Details").child("Popover body"),
        command::command("catalog-command", "Find command", notify).items([
            command::CommandEntry::new("save", "Save file"),
            command::CommandEntry::new("open", "Open file"),
        ]),
        html::output()
            .id("catalog-result")
            .child(move || notified.get()),
    );
    let collections = (
        html::div().class("px-12").child(carousel::carousel("Slides").slides(["First slide", "Second slide"])),
        resizable::resizable("Pane width").panels("Preview pane", "Editor pane"),
        chart::chart("Orders").data([
            chart::ChartPoint::new("Monday", 6.),
            chart::ChartPoint::new("Tuesday", 8.),
        ]),
        questionnaire::questionnaire([
            questionnaire::Question::new(
                "Choose a plan",
                questionnaire::AnswerType::Single(vec!["Free".into(), "Team".into()]),
            ),
            questionnaire::Question::new("Team name", questionnaire::AnswerType::Text),
        ])
        .on_submit(move |answers| notify(answers[1][0].clone())),
        data_table::data_table("People", ["Name", "City"])
            .page_size(1)
            .rows([["Zoe", "Paris"], ["Ada", "London"]]),
    );
    html::main().child((navigation, controls, overlays, collections))
}

pub fn other_families() -> impl IntoView {
    let open = RwSignal::new(false);
    let state = sidebar::SidebarState::new("example-sidebar", false);
    let layouts = (
        aspect_ratio::aspect_ratio(1.5).child("Poster"),
        attachment::attachment().child(attachment::attachment_title().child("notes.txt")),
        avatar::avatar().child(avatar::avatar_fallback().child("AB")),
        badge::badge()
            .variant(badge::BadgeVariant::Outline)
            .child("Draft"),
        breadcrumb::breadcrumb().child(breadcrumb::breadcrumb_list().child(
            breadcrumb::breadcrumb_item().child(breadcrumb::breadcrumb_page().child("Home")),
        )),
        bubble::bubble().child("Message bubble"),
        button_group::button_group().child(button_group::button_group_text().child("Filters")),
        card::card().child(card::card_header().child(card::card_title().child("Library"))),
        code_block::code_block().child((
            code_block::code_block_copy_button("let x = 1;"),
            code_block::code_block_content().child("let x = 1;"),
        )),
        collapsible::collapsible("Sources", "Source details"),
        direction::direction("rtl").child("RTL"),
        empty::empty().child(empty::empty_title().child("No messages")),
    );
    let forms = (
        date_picker::date_picker("Choose date")
            .default_value(calendar::DateValue::new(2026, 6, 1))
            .name("date")
            .render(),
        calendar::calendar()
            .default_value(calendar::DateValue::new(2026, 6, 1))
            .show_week_number(true)
            .is_date_unavailable(|day| day.day == 2)
            .render(),
        combobox::combobox("city", "City").options([
            combobox::ComboBoxItem::new("ny", "New York"),
            combobox::ComboBoxItem::new("la", "Los Angeles"),
        ]),
        combobox::combobox("tags", "Tags").multiple(true).options([
            combobox::ComboBoxItem::new("rs", "Rust"),
            combobox::ComboBoxItem::new("js", "JavaScript"),
        ]),
        field::field().child((
            label::label().attr("for", "comment").child("Comment"),
            textarea::textarea().id("comment"),
        )),
        input_group::input_group()
            .child(input_group::input_group_input().attr("aria-label", "Amount")),
        native_select::native_select().child(
            native_select::native_select_option()
                .value("one")
                .child("One"),
        ),
        progress::progress().value(40.).label("Upload").render(),
        slider::slider().label("Volume").default_value(25.).render(),
        pagination::pagination(1usize, 3usize)
            .label("Pages")
            .render(),
    );
    let overlays = (
        alert_dialog::alert_dialog(open, "Confirm")
            .child(alert_dialog::alert_dialog_title().child("Confirm")),
        drawer::drawer(open, "Preferences").child(drawer::drawer_title().child("Preferences")),
        sheet::sheet(open, "Filters").child(sheet::sheet_title().child("Filters")),
        context_menu::context_menu("Context actions", "Menu target")
            .placement(preview_portal::PopupPlacement::default())
            .child(context_menu::context_menu_item("cut").child("Cut")),
        tooltip::tooltip("Help text").child(html::button().child("Help")),
        hover_card::hover_card("Author", html::button().child("Author details")).child("Biography"),
        menubar::menubar().child((
            menubar::menubar_menu("File").child(menubar::menubar_item("new").child("New")),
            menubar::menubar_menu("Edit").child(menubar::menubar_item("paste").child("Paste")),
        )),
        navigation_menu::navigation_menu().child(navigation_menu::navigation_menu_disclosure(
            "Products",
            navigation_menu::navigation_menu_link()
                .href("/products")
                .child("All products"),
        )),
        sonner::toaster().children(|| {
            let queue = toast::use_toast_queue();
            html::button()
                .on(leptos::ev::click, move |_| {
                    queue.push_message("Saved successfully")
                })
                .child("Notify")
        }),
    );
    let text = (
        alert::alert().child(alert::alert_title().child("Information")),
        kbd::kbd().child("Ctrl"),
        item::item().child(item::item_title().child("File")),
        marker::marker().child(marker::marker_content().child("Today")),
        message::message().child(message::message_content().child("Hello")),
        message_scroller::message_scroller("History")
            .child(message_scroller::message_scroller_item().child("Last message")),
        scroll_area::scroll_area().child("Scrollable content"),
        separator::separator().render(),
        sidebar::sidebar_trigger(state),
        sidebar::sidebar(state).child("Navigation"),
        skeleton::skeleton(),
        spinner::spinner(),
        typography::h2().child("Typography"),
        trace::trace().child(trace::trace_line().child("Step")),
    );
    (layouts, forms, overlays, text)
}
