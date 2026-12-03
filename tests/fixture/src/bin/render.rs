use leptos::prelude::*;
fn main() {
    any_spawner::Executor::init_futures_executor().ok();
    let owner = Owner::new();
    let html = owner.with(|| untrack(|| milestone_example::app().to_html()));
    print!("{html}");
}
