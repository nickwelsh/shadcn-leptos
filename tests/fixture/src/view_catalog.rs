//! Public component tags exercised after a fresh CLI install.
use crate::components::ui::{select::SelectItem, *};
use leptos::prelude::*;

pub fn examples() -> impl IntoView {
    let checked = RwSignal::new(false);
    let selected = RwSignal::new(Some(String::from("account")));
    let sidebar = sidebar::SidebarState::new("view-sidebar", true);
    let menu_result = RwSignal::new("");

    view! {
        <main id="view-catalog">
            <card::Card size=card::CardSize::Sm class="view-card" attr:id="view-settings">
                <card::CardHeader><card::CardTitle>"Settings"</card::CardTitle></card::CardHeader>
                <card::CardContent>
                    <tabs::Tabs id="view-tabs" label="Settings" default_value="account"
                        value=selected on_change=Callback::new(move |value| selected.set(value))>
                        <tabs::TabsList>
                            <tabs::TabsTrigger key="account">"Account"</tabs::TabsTrigger>
                            <tabs::TabsTrigger key="billing">"Billing"</tabs::TabsTrigger>
                        </tabs::TabsList>
                        <tabs::TabsContent key="account">"Account preferences"</tabs::TabsContent>
                        <tabs::TabsContent key="billing">"Billing preferences"</tabs::TabsContent>
                    </tabs::Tabs>
                    <accordion::Accordion default_open=vec!["shipping".into()]>
                        <accordion::AccordionItem key="shipping">
                            <accordion::AccordionTrigger>"Shipping"</accordion::AccordionTrigger>
                            <accordion::AccordionContent>"Delivery takes two days."</accordion::AccordionContent>
                        </accordion::AccordionItem>
                    </accordion::Accordion>
                    <collapsible::Collapsible id="view-disclosure" default_expanded=true>
                        <collapsible::CollapsibleTrigger>"Sources"</collapsible::CollapsibleTrigger>
                        <collapsible::CollapsibleContent>"Source details"</collapsible::CollapsibleContent>
                    </collapsible::Collapsible>
                </card::CardContent>
            </card::Card>
            <field::Field>
                <label::Label attr:r#for="view-input">"Name"</label::Label>
                <input::Input attr:id="view-input" attr:name="name"/>
                <textarea::Textarea attr:aria-label="Notes"/>
                <input_group::InputGroup>
                    <input_group::InputGroupInput attr:aria-label="Amount"/>
                </input_group::InputGroup>
                <checkbox::Checkbox name="notify" selected=checked
                    on_change=Callback::new(move |next| checked.set(next))>"Notify me"</checkbox::Checkbox>
                <switch::Switch>"Airplane mode"</switch::Switch>
                <radio_group::RadioGroup name="delivery" label="Delivery" default_value="express">
                    <radio_group::RadioGroupItem value="standard">"Standard"</radio_group::RadioGroupItem>
                    <radio_group::RadioGroupItem value="express">"Express"</radio_group::RadioGroupItem>
                </radio_group::RadioGroup>
                <toggle::Toggle>"Bold"</toggle::Toggle>
                <toggle_group::ToggleGroup label="Alignment">
                    <toggle_group::ToggleGroupItem value="left">"Left"</toggle_group::ToggleGroupItem>
                    <toggle_group::ToggleGroupItem value="right">"Right"</toggle_group::ToggleGroupItem>
                </toggle_group::ToggleGroup>
                <native_select::NativeSelect name="fruit" label="Fruit">
                    <native_select::NativeSelectOption attr:value="apple">"Apple"</native_select::NativeSelectOption>
                </native_select::NativeSelect>
                <select::Select id="view-select" label="Fruit" default_value="pear">
                    <SelectItem slot value="apple" label="Apple"/>
                    <SelectItem slot value="pear" label="Pear"/>
                </select::Select>
                <combobox::Combobox id="view-combobox" label="City" options=vec![combobox::ComboBoxItem::new("ny", "New York")]/>
                <calendar::Calendar default_value=calendar::DateValue::new(2026, 6, 1)/>
                <date_picker::DatePicker label="Date" name="date"/>
                <input_otp::InputOTP label="Verification code" length=2>
                    <input_otp::InputOTPGroup>
                        <input_otp::InputOTPSlot index=0/>
                        <input_otp::InputOTPSlot index=1/>
                    </input_otp::InputOTPGroup>
                </input_otp::InputOTP>
                <progress::Progress label="Upload" value=40.0/>
                <slider::Slider label="Volume" default_value=25.0/>
                <button::Button variant=button::ButtonVariant::Outline attr:id="view-save">"Save"</button::Button>
            </field::Field>
            <dialog::Dialog>
                <dialog::DialogTrigger>"Edit profile"</dialog::DialogTrigger>
                <dialog::DialogContent label="Profile">
                    <dialog::DialogHeader><dialog::DialogTitle>"Profile"</dialog::DialogTitle></dialog::DialogHeader>
                    <dialog::DialogClose>"Done"</dialog::DialogClose>
                </dialog::DialogContent>
            </dialog::Dialog>
            <alert_dialog::AlertDialog open=RwSignal::new(false) label="Confirm">
                <alert_dialog::AlertDialogTitle>"Confirm"</alert_dialog::AlertDialogTitle>
            </alert_dialog::AlertDialog>
            <sheet::Sheet open=RwSignal::new(false) label="Filters"><sheet::SheetTitle>"Filters"</sheet::SheetTitle></sheet::Sheet>
            <drawer::Drawer open=RwSignal::new(false) label="Options"><drawer::DrawerTitle>"Options"</drawer::DrawerTitle></drawer::Drawer>
            <dropdown_menu::DropdownMenu label="Actions">
                <dropdown_menu::DropdownMenuItem value="rename" on_action=Callback::new(move |()| menu_result.set("Renamed"))>
                    "Rename"
                </dropdown_menu::DropdownMenuItem>
            </dropdown_menu::DropdownMenu>
            <output id="view-menu-result">{menu_result}</output>
            <context_menu::ContextMenu label="Context actions" trigger=view! { <span>"Menu target"</span> }.into_any()>
                <context_menu::ContextMenuItem value="cut">"Cut"</context_menu::ContextMenuItem>
            </context_menu::ContextMenu>
            <menubar::Menubar>
                <menubar::MenubarMenu label="File">
                    <menubar::MenubarItem key="new">"New"</menubar::MenubarItem>
                </menubar::MenubarMenu>
            </menubar::Menubar>
            <navigation_menu::NavigationMenu>
                <navigation_menu::NavigationMenuList>
                    <navigation_menu::NavigationMenuItem>
                        <navigation_menu::NavigationMenuLink attr:href="/products">"Products"</navigation_menu::NavigationMenuLink>
                    </navigation_menu::NavigationMenuItem>
                </navigation_menu::NavigationMenuList>
            </navigation_menu::NavigationMenu>
            <popover::Popover label="Details"><popover::PopoverTitle>"Popover body"</popover::PopoverTitle></popover::Popover>
            <tooltip::Tooltip label="Help text"><button>"Help"</button></tooltip::Tooltip>
            <hover_card::HoverCard label="Author" trigger=view! { <button>"Author"</button> }.into_any()>
                "Biography"
            </hover_card::HoverCard>
            <command::Command id="view-command" label="Find command" action=Callback::new(|_| ())
                entries=vec![command::CommandItem::new("save", "Save file")]/>
            <toast::Toaster/>
            <sonner::Toaster/>
            <sidebar::SidebarProvider>
                <sidebar::SidebarTrigger state=sidebar/>
                <sidebar::Sidebar state=sidebar><sidebar::SidebarHeader>"Navigation"</sidebar::SidebarHeader></sidebar::Sidebar>
                <sidebar::SidebarInset>"Page"</sidebar::SidebarInset>
            </sidebar::SidebarProvider>
            <carousel::Carousel label="Slides" slides=vec![view! { <p>"First slide"</p> }.into_any()]/>
            <chart::Chart label="Orders" points=vec![chart::ChartPoint::new("Monday", 6.0)]/>
            <data_table::DataTable label="People" columns=vec!["Name".into()] rows=vec![vec!["Ada".into()]]/>
            <resizable::Resizable label="Pane width" panels=vec![resizable::resizable_panel("One"), resizable::resizable_panel("Two")]/>
            <questionnaire::Questionnaire questions=vec![questionnaire::Question::new("Name", questionnaire::AnswerType::Text)]
                on_submit=Callback::new(|_| ())/>
            <pagination::Pagination page=1usize count=3usize/>
            <table::TableContainer><table::Table>
                <table::TableHeader><table::TableRow><table::TableHead>"Item"</table::TableHead></table::TableRow></table::TableHeader>
                <table::TableBody><table::TableRow><table::TableCell>"Tea"</table::TableCell></table::TableRow></table::TableBody>
            </table::Table></table::TableContainer>
            <alert::Alert><alert::AlertTitle>"Information"</alert::AlertTitle></alert::Alert>
            <aspect_ratio::AspectRatio ratio=1.5>"Poster"</aspect_ratio::AspectRatio>
            <attachment::Attachment><attachment::AttachmentTitle>"notes.txt"</attachment::AttachmentTitle></attachment::Attachment>
            <avatar::Avatar><avatar::AvatarFallback>"AB"</avatar::AvatarFallback></avatar::Avatar>
            <badge::Badge variant=badge::BadgeVariant::Outline>"Draft"</badge::Badge>
            <breadcrumb::Breadcrumb><breadcrumb::BreadcrumbList><breadcrumb::BreadcrumbItem>
                <breadcrumb::BreadcrumbPage>"Home"</breadcrumb::BreadcrumbPage>
            </breadcrumb::BreadcrumbItem></breadcrumb::BreadcrumbList></breadcrumb::Breadcrumb>
            <bubble::Bubble><bubble::BubbleContent>"Message bubble"</bubble::BubbleContent></bubble::Bubble>
            <button_group::ButtonGroup><button_group::ButtonGroupText>"Filters"</button_group::ButtonGroupText></button_group::ButtonGroup>
            <code_block::CodeBlock><code_block::CodeBlockContent>"let x = 1;"</code_block::CodeBlockContent></code_block::CodeBlock>
            <direction::DirectionProvider direction="rtl"><span>"RTL"</span></direction::DirectionProvider>
            <empty::Empty><empty::EmptyTitle>"No messages"</empty::EmptyTitle></empty::Empty>
            <item::Item><item::ItemTitle>"File"</item::ItemTitle></item::Item>
            <kbd::Kbd>"Ctrl"</kbd::Kbd>
            <marker::Marker><marker::MarkerContent>"Today"</marker::MarkerContent></marker::Marker>
            <message::Message><message::MessageContent>"Hello"</message::MessageContent></message::Message>
            <message_scroller::MessageScroller label="History">
                <message_scroller::MessageScrollerItem>"Last message"</message_scroller::MessageScrollerItem>
            </message_scroller::MessageScroller>
            <scroll_area::ScrollArea>"Scrollable content"</scroll_area::ScrollArea>
            <separator::Separator/>
            <skeleton::Skeleton/>
            <spinner::Spinner/>
            <trace::Trace><trace::TraceLine>"Step"</trace::TraceLine></trace::Trace>
            <typography::H2>"Typography"</typography::H2>
        </main>
    }
}

#[cfg(all(test, feature = "ssr"))]
#[test]
fn renders_nested_parts_and_attributes() {
    any_spawner::Executor::init_futures_executor().ok();
    let owner = Owner::new();
    let html = owner.with(|| untrack(|| examples().to_html()));

    // Match stable attributes and accessible state, independent of SSR markers.
    let card = html
        .split('<')
        .find(|tag| tag.contains("id=\"view-settings\""))
        .unwrap();
    assert!(card.contains("data-size=\"sm\""));
    assert!(card.contains("view-card"));
    let default_card = owner.with(|| untrack(|| view! { <card::Card/> }.to_html()));
    let base = default_card
        .split("class=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(!base.trim().is_empty());
    assert!(base.split_whitespace().all(|class| card.contains(class)));
    assert!(html.contains("for=\"view-input\""));
    assert!(html.contains("aria-controls=\"leptos-aria-tab-panel-view-tabs-account\""));
    assert!(html.contains("aria-selected=\"true\""));
    assert!(html.contains("Account preferences"));
    assert!(!html.contains("Billing preferences"));
    assert!(html.contains("Source details"));
    assert!(html.contains("Pear"));
    assert!(html.contains("aria-label=\"Profile\""));
    assert_eq!(html.matches("data-slot=\"input-otp-slot\"").count(), 2);
}
