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
            input: "{{questionnaire.QuestionnaireInput.QuestionnairePrimitive_Input1}}",
            actions: "{{questionnaire.QuestionnaireActions.div1}}",
            previous: "{{questionnaire.QuestionnairePrevious.QuestionnairePrimitive_Previous1}} {{button.base}} {{button.variant.outline}} {{button.size.default}}",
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
        let heading = NodeRef::<html::Legend>::new();
        let field = move || {
            let index = page.get();
            let q = questions.with_value(|qs| qs.get(index).cloned())?;
            let choices = match q.answers {
                AnswerType::Text => html::input()
                    .attr("type", "text")
                    .attr("aria-label", q.title.clone())
                    .class(questionnaire_style().input().classes())
                    .prop(
                        "value",
                        answers.with_untracked(|a| a[index].first().cloned().unwrap_or_default()),
                    )
                    .on(leptos::ev::input, move |e| {
                        answers.update(|a| a[index] = vec![event_target_value(&e)]);
                        invalid.set(false);
                    })
                    .into_any(),
                ref kind => {
                    let multiple = matches!(kind, AnswerType::Multiple(_));
                    let (AnswerType::Single(options) | AnswerType::Multiple(options)) = kind else {
                        unreachable!()
                    };
                    html::div()
                        .class(questionnaire_style().choices().classes())
                        .child(
                            options
                                .iter()
                                .cloned()
                                .map(|option| {
                                    let key = option.clone();
                                    let value = option.clone();
                                    html::label()
                                        .class(questionnaire_style().choice().classes())
                                        .child((
                                            html::input()
                                                .attr(
                                                    "type",
                                                    if multiple { "checkbox" } else { "radio" },
                                                )
                                                .name("answer")
                                                .prop("checked", move || {
                                                    answers.with(|a| a[index].contains(&key))
                                                })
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
                                            option,
                                        ))
                                })
                                .collect_view(),
                        )
                        .into_any()
                }
            };
            Some(
                html::fieldset()
                    .class(questionnaire_style().item().classes())
                    .child((
                        html::legend()
                            .node_ref(heading)
                            .attr("tabindex", "-1")
                            .class(questionnaire_style().title().classes())
                            .child(q.title),
                        html::p()
                            .class(questionnaire_style().description().classes())
                            .child(q.description),
                        choices,
                    )),
            )
        };
        Effect::new(move |was: Option<usize>| {
            let index = page.get();
            if was.is_some_and(|v| v != index) {
                if let Some(el) = heading.get() {
                    let _ = el.focus();
                }
            }
            index
        });
        let form = html::form()
            .attr("data-slot", "questionnaire")
            .class(questionnaire_style().base().classes())
            .on(leptos::ev::submit, move |e| {
                e.prevent_default();
                let i = page.get_untracked();
                if i >= count {
                    return;
                }
                if questions.with_value(|qs| qs[i].required)
                    && answers.with_untracked(|a| a[i].iter().all(|s| s.trim().is_empty()))
                {
                    invalid.set(true);
                    return;
                }
                if i + 1 < count {
                    page.set(i + 1);
                } else {
                    submit(answers.get_untracked());
                }
            })
            .child((
                html::p()
                    .attr("role", "status")
                    .class(questionnaire_style().progress().classes())
                    .child(move || format!("{} of {count}", page.get() + 1)),
                field,
                html::p()
                    .attr("role", "alert")
                    .hidden(move || !invalid.get())
                    .class(questionnaire_style().error().classes())
                    .child("An answer is required."),
                html::div()
                    .class(questionnaire_style().actions().classes())
                    .child((
                        html::button()
                            .attr("type", "button")
                            .class(questionnaire_style().previous().classes())
                            .disabled(move || page.get() == 0)
                            .on(leptos::ev::click, move |_| {
                                page.update(|p| *p = p.saturating_sub(1));
                                invalid.set(false);
                            })
                            .child("Previous"),
                        html::button()
                            .attr("type", "submit")
                            .class(questionnaire_style().next().classes())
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
