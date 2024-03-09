use dioxus::{html::button, prelude::*};

use crate::MyRoute;
use dioxus_router::hooks::use_navigator;

#[component]
pub fn Home(cx: Scope) -> Element {
    let first_click = move |event: MouseEvent| {
        log::debug!("first is clicked");
        let nav = use_navigator(cx);
        nav.push(MyRoute::First);
    };
    let second_click = move |event: MouseEvent| {
        log::debug!("second is clicked");
        let nav = use_navigator(cx);
        nav.push(MyRoute::Second);
    };

    cx.render(rsx!(
        div { class: "min-h-full",
            nav { class: "bg-gray-800",
                div { class: "mx-auto max-w-7xl px-4 sm:px-6 lg:px-8",
                    div { class: "flex h-16 items-center justify-between",
                        div { class: "flex items-center",
                            div { class: "flex-shrink-0",
                                img {
                                    class: "h-8 w-8",
                                    src: "https://tailwindui.com/img/logos/mark.svg?color=indigo&shade=500",
                                    alt: "Your Company"
                                }
                            }
                            div { class: "hidden md:block",
                                div { class: "ml-10 flex items-baseline space-x-4",
                                    button {
                                        onclick: first_click,
                                        class: "bg-gray-900 text-white rounded-md px-3 py-2 text-sm font-medium",
                                        "aria-current": "page",
                                        "First"
                                    }
                                    button {
                                        onclick: second_click,
                                        class: "text-gray-300 hover:bg-gray-700 hover:text-white rounded-md px-3 py-2 text-sm font-medium",
                                        "Second"
                                    }
                                    button { class: "text-gray-300 hover:bg-gray-700 hover:text-white rounded-md px-3 py-2 text-sm font-medium",
                                        "Projects"
                                    }
                                    button { class: "text-gray-300 hover:bg-gray-700 hover:text-white rounded-md px-3 py-2 text-sm font-medium",
                                        "Calendar"
                                    }
                                    button { class: "text-gray-300 hover:bg-gray-700 hover:text-white rounded-md px-3 py-2 text-sm font-medium",
                                        "Reports"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    ))
}
