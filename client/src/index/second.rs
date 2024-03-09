use dioxus::{html::button, prelude::*};

use crate::MyRoute;
use dioxus_router::hooks::use_navigator;

#[component]
pub fn Second(cx: Scope) -> Element {
    cx.render(rsx!( h1 { "hello my is second page" } ))
}
