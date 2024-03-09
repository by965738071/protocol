use crate::MyRoute;
use dioxus::prelude::*;

use dioxus_router::prelude::*;

use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Online{
    pub ip:String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendParams{
    pub ip:String,
    pub msg:String,
}

#[component]
pub  fn First(cx: Scope) -> Element {


    //获取客户端在线列表
    let addr = "http://127.0.0.1:3000/info";
  

    let future = use_future(cx, (), |_| async move {
    reqwest::get(addr)
        .await
       .expect("请求数据失败")
        .json::<Vec<Online>>()
        .await
    });
    let msg = use_state(cx, String::new);
    let msg_oninput = move |event: Event<FormData>| {
        msg.set(event.value.clone());
    };

    let send_button = move |event: MouseEvent| {
        
        
    let send_url = "http://127.0.0.1:3000/msg";
    let send_result= use_future(cx,(),|_|async move {
        reqwest::Client::new().post(send_url).header("Content-Type", "application/json").json(&SendParams{ip:"".to_owned(),msg:"".to_owned()}).send().await.expect("error").json::<String>().await
       
    });
    }; 
    cx.render(rsx!(
        Link { to: MyRoute::Home {}, "返回首页" }
        table { class: "w-full text-left table-auto min-w-max",
            thead {
                tr {
                    th { class: "p-4 border-b border-blue-gray-100 bg-blue-gray-50",
                        p { class: "block font-sans text-sm antialiased font-normal leading-none text-blue-gray-900 opacity-70",
                            "表头1"
                        }
                    }
                }
            }

            tbody {

                cx.render(
                
                    match future.value() {
                        Some(Ok(values)) => {
                            rsx!{
                            for row in values {
                                    tr {
                                        td { class: "p-4 border-b border-blue-gray-45",
                                            div{ class: "block font-sans text-sm antialiased font-normal leading-normal text-blue-gray-900",
                                                "{row.ip}", 
                                                input {
                                                    oninput: msg_oninput,
                                                    placeholder: "发送内容",
                                                    r#type: "msg",
                                                    id: "msg",
                                                    name: "msg",
                                                    class: "w-full border rounded-md py-2 px-3 text-gray-600 focus:outline-none focus:ring-2 focus:ring-green-400"
                                                },
                                                button {
                                                    onclick: send_button,
                                                    class: "w-full bg-green-600 hover:bg-green-700 text-white font-bold py-2 rounded-md focus:outline-none focus:ring-2 focus:ring-green-400",
                                                    "发送"
                                                }
                                            }
                
                                        }
                                    }
                                }
                            }
                        },
                        Some(Err(_)) => rsx! { div { "Loading   failed" } },
                        None => rsx! { div { "Loading ..." } },
                    }
                        
                    
                )
            }
        }
    ))
}
