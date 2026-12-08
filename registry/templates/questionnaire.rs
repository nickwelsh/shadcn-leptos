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
pub enum AnswerType {
    Text,
    Single(Vec<String>),
    Multiple(Vec<String>),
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
}
pub fn questionnaire(questions: impl IntoIterator<Item = Question>) -> QuestionnaireBuilder {
    QuestionnaireBuilder {
        questions: questions.into_iter().collect(),
    }
}
impl QuestionnaireBuilder {
    pub fn on_submit(
        self,
        submit: impl Fn(Vec<Vec<String>>) + Send + Sync + 'static,
    ) -> impl IntoView {
        let count = self.questions.len();
        let questions = StoredValue::new(self.questions);
        let page = RwSignal::new(0usize);
        let answers = RwSignal::new(vec![Vec::<String>::new(); count]);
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
                            .class(questionnaire_style().input().classes())
                            .prop(
                                "value",
                                answers.with_untracked(|a| {
                                    a[index].first().cloned().unwrap_or_default()
                                }),
                            )
                            .on(leptos::ev::input, move |e| {
                                answers.update(|a| a[index] = vec![event_target_value(&e)]);
                                invalid.set(false);
                            }),
                    )
                    .into_any(),
                ref kind => {
                    let multiple = matches!(kind, AnswerType::Multiple(_));
                    let (AnswerType::Single(options) | AnswerType::Multiple(options)) = kind else {
                        unreachable!()
                    };
                    html::div()
                        .attr("data-slot", "questionnaire-choices")
                        .class(questionnaire_style().choices().classes())
                        .child(
                            options
                                .iter()
                                .cloned()
                                .enumerate()
                                .map(|(n, option)| {
                                    let key = option.clone();
                                    let value = option.clone();
                                    let selected = StoredValue::new(key);
                                    let checked = move || {
                                        answers
                                            .with(|a| selected.with_value(|k| a[index].contains(k)))
                                    };
                                    let kind = if multiple { "checkbox" } else { "radio" };
                                    html::label()
                                        .attr("data-slot", "questionnaire-choice")
                                        .attr("data-type", kind)
                                        .attr("data-checked", move || checked().then_some(""))
                                        .attr("data-unchecked", move || (!checked()).then_some(""))
                                        .attr("data-invalid", move || invalid.get().then_some(""))
                                        .class(questionnaire_style().choice().classes())
                                        .child((
                                            html::input()
                                                .node_ref(if n == 0 {
                                                    first_control
                                                } else {
                                                    NodeRef::new()
                                                })
                                                .attr("data-slot", "questionnaire-choice-input")
                                                .attr("type", kind)
                                                .attr("value", option.clone())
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
                                                .child(option),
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
                            .child(if q.required {
                                "Choose an answer to continue."
                            } else {
                                "Choose an answer or skip this question."
                            }),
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
            } else if answers.with_untracked(|a| a[i].iter().all(|s| s.trim().is_empty())) {
                invalid.set(true);
                if let Some(el) = first_control.get_untracked() {
                    let _ = el.focus();
                }
                return;
            }
            invalid.set(false);
            if i + 1 < count {
                page.set(i + 1);
            } else {
                submit(answers.get_untracked());
            }
        };
        let advance = StoredValue::new(advance);
        let progress_text = move || format!("Question {} of {count}", page.get() + 1);
        let form = html::form()
            .attr("data-slot", "questionnaire")
            .class(questionnaire_style().base().classes())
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
                    .class(questionnaire_style().actions().classes())
                    .child((
                        html::button()
                            .attr("data-slot", "questionnaire-previous")
                            .attr("type", "button")
                            .class(questionnaire_style().previous().classes())
                            .hidden(move || page.get() == 0)
                            .on(leptos::ev::click, move |_| {
                                page.update(|p| *p = p.saturating_sub(1));
                                invalid.set(false);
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
            ));
        (count > 0).then_some(form)
    }
}
