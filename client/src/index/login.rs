use crate::MyRoute;
use dioxus::prelude::*;
use dioxus_router::hooks::use_navigator;

#[component]
pub fn Login(cx: Scope) -> Element {
    let username = use_state(cx, String::new);
    let password = use_state(cx, String::new);

    let username_oninput = move |event: Event<FormData>| {
        username.set(event.value.clone());
    };
    let password_oninput = move |event: Event<FormData>| {
        password.set(event.value.clone());
    };

    let login_button = move |event: MouseEvent| {
        log::debug!("username={:?},password={:?}", username, password);
        let nav = use_navigator(cx);
        nav.push(MyRoute::Home);
    };

    render!(
        div {
            h1 { class: "text-3xl bg-green-500 text-center", "TCP DATA CONTROL" }
            div { class: "mb-8 flex",
                label { r#for: "username", class: "block text-gray-600 font-semibold mb-2", "username" }
                input {
                    oninput: username_oninput,
                    placeholder: "username",
                    r#type: "text",
                    id: "username",
                    name: "username",
                    class: "w-full border rounded-md py-2 px-3 text-gray-600 focus:outline-none focus:ring-2 focus:ring-green-400"
                }
            }

            div { class: "mb-8 flex",
                label { r#for: "password", class: "block text-gray-600 font-semibold mb-2", "password" }
                input {
                    oninput: password_oninput,
                    placeholder: "password",
                    r#type: "password",
                    id: "password",
                    name: "password",
                    class: "w-full border rounded-md py-2 px-3 text-gray-600 focus:outline-none focus:ring-2 focus:ring-green-400"
                }
            }

            button {
                onclick: login_button,
                class: "w-full bg-green-600 hover:bg-green-700 text-white font-bold py-2 rounded-md focus:outline-none focus:ring-2 focus:ring-green-400",
                "Login"
            }
        }
    )
}
