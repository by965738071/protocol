use dioxus::prelude::*;
use dioxus_router::components::{Link, Outlet};

use crate::MyRoute;
#[component]
pub fn Wrapper(cx: Scope) -> Element {
    render! {
        header {
        }
        Outlet::<MyRoute> {}
        footer {}
    }
}
