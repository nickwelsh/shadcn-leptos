use super::icons::{CHECKBOX_CHECK, icon_with_slot};
use leptos::{html, prelude::*};
use tailwind_variants::tv;

tv! {
    pub questionnaire_style {
        slots: {
            base: "{{questionnaire.Questionnaire.QuestionnairePrimitive_Root1}}",
            progress: "{{questionnaire.QuestionnaireProgress.QuestionnairePrimitive_Progress1}}",
            item: "{{questionnaire.QuestionnaireItem.QuestionnairePrimitive_Item1}}",
            title: "{{questionnaire.QuestionnaireTitle.QuestionnairePrimitive_Title1}}",
            description: "{{questionnaire.QuestionnaireDescription.QuestionnairePrimitive_Description1}}",
            choices: "{{questionnaire.QuestionnaireChoices.QuestionnairePrimitive_Choices1}}",
            choice: "{{questionnaire.QuestionnaireChoice.QuestionnairePrimitive_Choice1}}",
            choice_input: "{{questionnaire.QuestionnaireChoice.QuestionnairePrimitive_ChoiceInput1}}",
            indicator: "{{questionnaire.QuestionnaireChoice.span1}}",
            dot: "{{questionnaire.QuestionnaireChoice.span2}}",
            check: "{{questionnaire.QuestionnaireChoice.IconPlaceholder1}}",
            choice_label: "{{questionnaire.QuestionnaireChoice.QuestionnairePrimitive_ChoiceLabel1}}",
            shortcut: "{{questionnaire.QuestionnaireChoice.QuestionnairePrimitive_ChoiceShortcut1}}",
            input_wrapper: "{{questionnaire.QuestionnaireInput.div1}}",
            input: "{{questionnaire.QuestionnaireInput.QuestionnairePrimitive_Input1}}",
            actions: "{{questionnaire.QuestionnaireActions.div1}}",
            previous: "{{questionnaire.QuestionnairePrevious.QuestionnairePrimitive_Previous1}} {{button.base}} {{button.variant.outline}} {{button.size.default}}",
            skip: "{{questionnaire.QuestionnaireSkip.QuestionnairePrimitive_Skip1}} {{button.base}} {{button.variant.outline}} {{button.size.default}}",
            submit: "{{questionnaire.QuestionnaireSubmit.QuestionnairePrimitive_Submit1}} {{button.base}} {{button.variant.default}} {{button.size.default}}",
            next: "{{questionnaire.QuestionnaireNext.QuestionnairePrimitive_Next1}} {{button.base}} {{button.variant.default}} {{button.size.default}}",
            error: "{{questionnaire.QuestionnaireError.QuestionnairePrimitive_Error1}}",
        },
    }
}

#[derive(Clone)]
pub struct QuestionnaireChoice {
    pub value: String,
    pub disabled: bool,
    content: Callback<(), AnyView>,
}
impl QuestionnaireChoice {
    pub fn new<V: IntoView + 'static>(
        value: impl Into<String>,
        content: impl Fn() -> V + Send + Sync + 'static,
    ) -> Self {
        Self {
            value: value.into(),
            disabled: false,
            content: Callback::new(move |_| content().into_any()),
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
#[derive(Clone, Copy)]
pub enum QuestionnaireShortcuts {
    Letters,
    Numbers,
}
#[derive(Clone, Copy)]
pub struct QuestionnaireActions {
    pub current: Signal<usize>,
    pub count: usize,
    pub previous: Callback<()>,
    pub next: Callback<()>,
    pub skip: Callback<()>,
}
#[derive(Clone)]
pub enum AnswerType {
    Text,
    Single(Vec<String>),
    Multiple(Vec<String>),
    RichSingle(Vec<QuestionnaireChoice>),
    RichMultiple(Vec<QuestionnaireChoice>),
}
#[derive(Clone)]
pub struct Question {
    pub title: String,
    pub description: String,
    pub answers: AnswerType,
    pub required: bool,
}
impl Question {
    pub fn new(title: impl Into<String>, answers: AnswerType) -> Self {
        Self {
            title: title.into(),
            description: String::new(),
            answers,
            required: true,
        }
    }
}
pub struct QuestionnaireBuilder {
    questions: Vec<Question>,
    current: Option<Signal<usize>>,
    on_item: Option<Callback<usize>>,
    on_answer: Option<Callback<(usize, Vec<String>)>>,
    shortcuts: Option<QuestionnaireShortcuts>,
    actions: Option<Callback<QuestionnaireActions, AnyView>>,
    error: Option<Callback<usize, AnyView>>,
}
pub fn questionnaire(questions: impl IntoIterator<Item = Question>) -> QuestionnaireBuilder {
    QuestionnaireBuilder {
        questions: questions.into_iter().collect(),
        current: None,
        on_item: None,
        on_answer: None,
        shortcuts: None,
        actions: None,
        error: None,
    }
}
impl QuestionnaireBuilder {
    pub fn current_item(mut self, current: impl Into<Signal<usize>>) -> Self {
        self.current = Some(current.into());
        self
    }
    pub fn on_item_change(mut self, f: impl Fn(usize) + Send + Sync + 'static) -> Self {
        self.on_item = Some(Callback::new(f));
        self
    }
    pub fn on_answer_change(
        mut self,
        f: impl Fn(usize, Vec<String>) + Send + Sync + 'static,
    ) -> Self {
        self.on_answer = Some(Callback::new(move |(i, a)| f(i, a)));
        self
    }
    pub fn shortcuts(mut self, mode: QuestionnaireShortcuts) -> Self {
        self.shortcuts = Some(mode);
        self
    }
    pub fn actions<V: IntoView + 'static>(
        mut self,
        f: impl Fn(QuestionnaireActions) -> V + Send + Sync + 'static,
    ) -> Self {
        self.actions = Some(Callback::new(move |a| f(a).into_any()));
        self
    }
    pub fn error<V: IntoView + 'static>(
        mut self,
        f: impl Fn(usize) -> V + Send + Sync + 'static,
    ) -> Self {
        self.error = Some(Callback::new(move |i| f(i).into_any()));
        self
    }
    pub fn on_submit(
        self,
        submit: impl Fn(Vec<Vec<String>>) + Send + Sync + 'static,
    ) -> impl IntoView {
        let count = self.questions.len();
        let questions = StoredValue::new(self.questions);
        let local_page = RwSignal::new(0usize);
        let page = self.current.unwrap_or_else(|| local_page.into());
        let set_page = move |index: usize| {
            if index >= count || index == page.get_untracked() {
                return;
            }
            if self.current.is_none() {
                local_page.set(index);
            }
            if let Some(cb) = self.on_item {
                cb.run(index);
            }
        };
        let answers = RwSignal::new(vec![Vec::<String>::new(); count]);
        let notify = move |index: usize| {
            if let Some(cb) = self.on_answer {
                cb.run((index, answers.with_untracked(|a| a[index].clone())));
            }
        };
        let invalid = RwSignal::new(false);
        let item = NodeRef::<html::Fieldset>::new();
        let first_control = NodeRef::<html::Input>::new();
        let field = move || {
            let index = page.get();
            let q = questions.with_value(|qs| qs.get(index).cloned())?;
            let choices = match q.answers {
                AnswerType::Text => html::div()
                    .attr("data-slot", "questionnaire-input-wrapper")
                    .class(questionnaire_style().input_wrapper().classes())
                    .child(
                        html::input()
                            .node_ref(first_control)
                            .attr("data-slot", "questionnaire-input")
                            .attr("type", "text")
                            .attr("aria-label", q.title.clone())
                            .attr("aria-invalid", move || invalid.get().then_some("true"))
                            .class(questionnaire_style().input().classes())
                            .prop(
                                "value",
                                answers.with_untracked(|a| {
                                    a[index].first().cloned().unwrap_or_default()
                                }),
                            )
                            .on(leptos::ev::input, move |e| {
                                answers.update(|a| a[index] = vec![event_target_value(&e)]);
                                notify(index);
                                invalid.set(false);
                            }),
                    )
                    .into_any(),
                ref kind => {
                    let multiple =
                        matches!(kind, AnswerType::Multiple(_) | AnswerType::RichMultiple(_));
                    let options = match kind {
                        AnswerType::Single(options) | AnswerType::Multiple(options) => options
                            .iter()
                            .map(|s| {
                                let text = s.clone();
                                QuestionnaireChoice::new(s.clone(), move || text.clone())
                            })
                            .collect::<Vec<_>>(),
                        AnswerType::RichSingle(options) | AnswerType::RichMultiple(options) => {
                            options.clone()
                        }
                        AnswerType::Text => unreachable!(),
                    };
                    let mut enabled_index = 0;
                    html::div()
                        .attr("data-slot", "questionnaire-choices")
                        .class(questionnaire_style().choices().classes())
                        .child(
                            options
                                .iter()
                                .cloned()
                                .map(|option| {
                                    let shortcut = if option.disabled {
                                        None
                                    } else {
                                        let i = enabled_index;
                                        enabled_index += 1;
                                        self.shortcuts.and_then(|mode| match mode {
                                            QuestionnaireShortcuts::Letters if i < 26 => {
                                                Some(((b'A' + i as u8) as char).to_string())
                                            }
                                            QuestionnaireShortcuts::Numbers if i < 9 => {
                                                Some((i + 1).to_string())
                                            }
                                            _ => None,
                                        })
                                    };
                                    let key = option.value.clone();
                                    let value = option.value.clone();
                                    let selected = StoredValue::new(key);
                                    let checked = move || {
                                        answers
                                            .with(|a| selected.with_value(|k| a[index].contains(k)))
                                    };
                                    let kind = if multiple { "checkbox" } else { "radio" };
                                    html::label()
                                        .attr("data-slot", "questionnaire-choice")
                                        .attr("data-type", kind)
                                        .attr("data-disabled", option.disabled.then_some(""))
                                        .attr("aria-disabled", option.disabled.to_string())
                                        .attr("data-shortcut", shortcut.clone())
                                        .attr("data-checked", move || checked().then_some(""))
                                        .attr("data-unchecked", move || (!checked()).then_some(""))
                                        .attr("data-invalid", move || invalid.get().then_some(""))
                                        .class(questionnaire_style().choice().classes())
                                        .child((
                                            html::input()
                                                .node_ref(
                                                    if !option.disabled && enabled_index == 1 {
                                                        first_control
                                                    } else {
                                                        NodeRef::new()
                                                    },
                                                )
                                                .attr("data-slot", "questionnaire-choice-input")
                                                .attr("type", kind)
                                                .attr("value", option.value.clone())
                                                .attr("aria-keyshortcuts", shortcut.clone())
                                                .disabled(option.disabled)
                                                .class(
                                                    questionnaire_style().choice_input().classes(),
                                                )
                                                .name("answer")
                                                .prop("checked", checked)
                                                .on(leptos::ev::change, move |e| {
                                                    let checked = event_target_checked(&e);
                                                    answers.update(|a| {
                                                        if !multiple {
                                                            a[index].clear();
                                                        }
                                                        a[index].retain(|v| v != &value);
                                                        if checked {
                                                            a[index].push(value.clone());
                                                        }
                                                    });
                                                    invalid.set(false);
                                                    notify(index);
                                                }),
                                            html::span()
                                                .attr("aria-hidden", "true")
                                                .attr("data-slot", "questionnaire-choice-indicator")
                                                .class(questionnaire_style().indicator().classes())
                                                .child((
                                                    html::span()
                                                        .attr(
                                                            "data-slot",
                                                            "questionnaire-choice-indicator-dot",
                                                        )
                                                        .class(
                                                            questionnaire_style().dot().classes(),
                                                        ),
                                                    icon_with_slot(
                                                        CHECKBOX_CHECK,
                                                        questionnaire_style().check().classes(),
                                                        "questionnaire-choice-indicator-check",
                                                    ),
                                                )),
                                            html::span()
                                                .attr("data-slot", "questionnaire-choice-label")
                                                .class(
                                                    questionnaire_style().choice_label().classes(),
                                                )
                                                .child(option.content.run(())),
                                            shortcut.map(|key| {
                                                html::span()
                                                    .attr("aria-hidden", "true")
                                                    .attr(
                                                        "data-slot",
                                                        "questionnaire-choice-shortcut",
                                                    )
                                                    .class(
                                                        questionnaire_style().shortcut().classes(),
                                                    )
                                                    .child(key)
                                            }),
                                        ))
                                })
                                .collect_view(),
                        )
                        .into_any()
                }
            };
            Some(
                html::fieldset()
                    .node_ref(item)
                    .attr("tabindex", "-1")
                    .attr("data-slot", "questionnaire-item")
                    .attr("aria-invalid", move || invalid.get().then_some("true"))
                    .class(questionnaire_style().item().classes())
                    .child((
                        html::legend()
                            .attr("data-slot", "questionnaire-title")
                            .class(questionnaire_style().title().classes())
                            .child(q.title),
                        (!q.description.is_empty()).then(|| {
                            html::p()
                                .attr("data-slot", "questionnaire-description")
                                .class(questionnaire_style().description().classes())
                                .child(q.description)
                        }),
                        choices,
                        html::p()
                            .attr("data-slot", "questionnaire-error")
                            .attr("role", move || invalid.get().then_some("alert"))
                            .hidden(move || !invalid.get())
                            .class(questionnaire_style().error().classes())
                            .child(self.error.map_or_else(
                                || {
                                    (if q.required {
                                        "Choose an answer to continue."
                                    } else {
                                        "Choose an answer or skip this question."
                                    })
                                    .into_any()
                                },
                                |f| f.run(index),
                            )),
                    )),
            )
        };
        Effect::new(move |was: Option<usize>| {
            let index = page.get();
            if was.is_some_and(|v| v != index) {
                if let Some(el) = item.get_untracked() {
                    let _ = el.focus();
                }
            }
            index
        });
        let advance = move |skip: bool| {
            let i = page.get_untracked();
            if i >= count {
                return;
            }
            if skip && !questions.with_value(|qs| qs[i].required) {
                answers.update(|a| a[i].clear());
                notify(i);
            } else if answers.with_untracked(|a| a[i].iter().all(|s| s.trim().is_empty())) {
                invalid.set(true);
                if let Some(el) = first_control.get_untracked() {
                    let _ = el.focus();
                }
                return;
            }
            invalid.set(false);
            if i + 1 < count {
                set_page(i + 1);
            } else {
                if let Some(missing) = questions.with_value(|qs| {
                    qs.iter().enumerate().find_map(|(n, q)| {
                        (q.required
                            && answers.with_untracked(|a| a[n].iter().all(|s| s.trim().is_empty())))
                        .then_some(n)
                    })
                }) {
                    set_page(missing);
                    invalid.set(true);
                    return;
                }
                submit(answers.get_untracked());
            }
        };
        let advance = StoredValue::new(advance);
        let progress_text = move || format!("Question {} of {count}", page.get() + 1);
        let previous = Callback::new(move |()| {
            set_page(page.get_untracked().saturating_sub(1));
            invalid.set(false);
        });
        let custom_actions = self.actions.map(|f| {
            f.run(QuestionnaireActions {
                current: page,
                count,
                previous,
                next: Callback::new(move |()| advance.with_value(|f| f(false))),
                skip: Callback::new(move |()| advance.with_value(|f| f(true))),
            })
        });
        let form = html::form()
            .attr("data-slot", "questionnaire")
            .class(questionnaire_style().base().classes())
            .on(leptos::ev::keydown, move |e| {
                if e.is_composing() || e.repeat() {
                    return;
                }
                if e.key() == "Enter"
                    && (e.ctrl_key() || e.meta_key())
                    && !e.alt_key()
                    && !e.shift_key()
                {
                    e.prevent_default();
                    advance.with_value(|f| f(false));
                    return;
                }
                if e.ctrl_key() || e.meta_key() || e.alt_key() {
                    return;
                }
                use leptos::wasm_bindgen::JsCast;
                let editing = e
                    .target()
                    .and_then(|t| t.dyn_into::<leptos::web_sys::HtmlInputElement>().ok())
                    .is_some_and(|i| !matches!(i.type_().as_str(), "radio" | "checkbox"));
                if editing {
                    return;
                }
                if self.shortcuts.is_some() {
                    if let Some(root) = item.get_untracked() {
                        let key = e.key().to_uppercase();
                        if key.len() != 1 || !key.chars().all(|c| c.is_ascii_alphanumeric()) {
                            return;
                        }
                        if let Ok(Some(control)) = root.query_selector(&format!(
                            "input[aria-keyshortcuts='{key}']:not(:disabled)"
                        )) {
                            e.prevent_default();
                            if let Some(control) = control.dyn_ref::<leptos::web_sys::HtmlElement>()
                            {
                                let _ = control.focus();
                                control.click();
                            }
                        }
                    }
                }
            })
            .on(leptos::ev::submit, move |e| {
                e.prevent_default();
                advance.with_value(|f| f(false));
            })
            .child((
                html::div()
                    .attr("data-slot", "questionnaire-progress")
                    .attr("role", "progressbar")
                    .attr("aria-label", "Questionnaire progress")
                    .attr("aria-live", "polite")
                    .attr("aria-valuemin", "1")
                    .attr("aria-valuemax", count.to_string())
                    .attr("aria-valuenow", move || (page.get() + 1).to_string())
                    .attr("aria-valuetext", progress_text)
                    .class(questionnaire_style().progress().classes())
                    .child(progress_text),
                field,
                html::div()
                    .attr("data-slot", "questionnaire-actions")
                    .hidden(self.actions.is_some())
                    .class(questionnaire_style().actions().classes())
                    .child((
                        html::button()
                            .attr("data-slot", "questionnaire-previous")
                            .attr("type", "button")
                            .class(questionnaire_style().previous().classes())
                            .hidden(move || page.get() == 0)
                            .on(leptos::ev::click, move |_| {
                                previous.run(());
                            })
                            .child("Previous"),
                        html::button()
                            .attr("data-slot", "questionnaire-skip")
                            .attr("type", "button")
                            .hidden(move || {
                                questions
                                    .with_value(|qs| qs.get(page.get()).is_none_or(|q| q.required))
                            })
                            .class(questionnaire_style().skip().classes())
                            .on(leptos::ev::click, move |_| advance.with_value(|f| f(true)))
                            .child("Skip"),
                        html::button()
                            .attr("data-slot", move || {
                                if page.get() + 1 == count {
                                    "questionnaire-submit"
                                } else {
                                    "questionnaire-next"
                                }
                            })
                            .attr("type", "submit")
                            .class(move || {
                                if page.get() + 1 == count {
                                    questionnaire_style().submit().classes()
                                } else {
                                    questionnaire_style().next().classes()
                                }
                            })
                            .child(move || {
                                if page.get() + 1 == count {
                                    "Submit"
                                } else {
                                    "Next"
                                }
                            }),
                    )),
                custom_actions,
            ));
        (count > 0).then_some(form)
    }
}

#[leptos::component]
pub fn Questionnaire(
    questions: Vec<Question>,
    #[prop(optional, into)] current_item: Option<Signal<usize>>,
    #[prop(optional)] on_item_change: Option<Callback<usize>>,
    #[prop(optional)] on_answer_change: Option<Callback<(usize, Vec<String>)>>,
    #[prop(optional)] shortcuts: Option<QuestionnaireShortcuts>,
    #[prop(optional)] actions: Option<Callback<QuestionnaireActions, AnyView>>,
    #[prop(optional)] error: Option<Callback<usize, AnyView>>,
    on_submit: Callback<Vec<Vec<String>>>,
) -> impl IntoView {
    let mut builder = questionnaire(questions);
    if let Some(current_item) = current_item {
        builder = builder.current_item(current_item);
    }
    if let Some(on_item_change) = on_item_change {
        builder = builder.on_item_change(move |a| on_item_change.run(a));
    }
    if let Some(on_answer_change) = on_answer_change {
        builder = builder.on_answer_change(move |a, b| on_answer_change.run((a, b)));
    }
    if let Some(shortcuts) = shortcuts {
        builder = builder.shortcuts(shortcuts);
    }
    if let Some(actions) = actions {
        builder = builder.actions(move |a| actions.run(a));
    }
    if let Some(error) = error {
        builder = builder.error(move |a| error.run(a));
    }
    builder.on_submit(move |answers| on_submit.run(answers))
}
