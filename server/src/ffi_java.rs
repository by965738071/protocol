use std::sync::Mutex;

use jni::objects::{GlobalRef, JObject, JValue};
use jni::sys::*;
use jni::JNIEnv;
use jni::{JavaVM, NativeMethod};
use log::info;
use std::ffi::c_void;

use lazy_static::lazy_static;

// 添加一个全局变量来缓存回调对象
lazy_static! {
    // jvm
    static ref JVM_GLOBAL: Mutex<Option<JavaVM>> = Mutex::new(None);
    //callback
    static ref JNI_CALLBACK: Mutex<Option<GlobalRef>> = Mutex::new(None);
}

macro_rules! jni_method {
    ( $method:tt, $signature:expr ) => {{
        jni::NativeMethod {
            name: jni::strings::JNIString::from(stringify!($method)),
            sig: jni::strings::JNIString::from($signature),
            fn_ptr: $method as *mut c_void,
        }
    }};
}

pub fn start_server(_env: JNIEnv, _obj: jobject) {
    crate::server::start_server();
}

/// 动态库被 java 加载时 会出发此函数, 在此动态注册本地方法
#[no_mangle]
#[allow(non_snake_case)]
pub fn JNI_OnLoad(jvm: JavaVM, _reserved: *mut c_void) -> jint {
    let class_name: &str = "Test";
    let jni_methods = [
        jni_method!(native_set_callback, "(LTest$RCallback;)V"),
        jni_method!(start_server, "()V"),
    ];

    let ok = register_natives(&jvm, class_name, jni_methods.as_ref());

    // 在动态库被java加载时, 缓存一个jvm到全局变量, 调用回调时使用
    let mut ptr_jvm = JVM_GLOBAL.lock().unwrap();
    *ptr_jvm = Some(jvm);

    ok
}

#[no_mangle]
pub fn native_set_callback(env: JNIEnv, _obj: jobject, callback: jobject) {
    // 创建一个全局引用,
    let callback = env
        .new_global_ref(unsafe { JObject::from_raw(callback) })
        .unwrap();

    // 添加到全局缓存
    let mut ptr_fn = JNI_CALLBACK.lock().unwrap();
    *ptr_fn = Some(callback);
}

/// 回调 Test 对象的 { void onStateChanged(int state) } 函数
pub fn call_java_callback(state: String) {
    call_jvm(&JNI_CALLBACK, move |obj: &JObject, env: &mut JNIEnv| {
        let message = env.new_string(&state).unwrap();

        let args: &[JValue] = &[(&message).into()];
        match env.call_method(obj, "onStateChanged", "(Ljava/lang/String;)V", args) {
            Ok(jvalue) => {
                info!("callback succeed: {:?}", jvalue);
            }
            Err(e) => {
                info!("callback failed : {:?}", e);
            }
        }
    });
}

///
/// # 封装jvm调用
pub fn call_jvm<F>(callback: &Mutex<Option<GlobalRef>>, run: F)
where
    F: Fn(&JObject, &mut JNIEnv) + Send + 'static,
{
    let ptr_jvm = JVM_GLOBAL.lock().unwrap();
    if (*ptr_jvm).is_none() {
        return;
    }
    let ptr_fn = callback.lock().unwrap();
    if (*ptr_fn).is_none() {
        return;
    }
    let jvm: &JavaVM = (*ptr_jvm).as_ref().unwrap();

    match jvm.attach_current_thread_permanently() {
        Ok(mut env) => {
            let obj = (*ptr_fn).as_ref().unwrap().as_obj();
            run(obj, &mut env);

            // 检查回调是否发生异常, 如果有异常发生,则打印并清空
            if let Ok(true) = env.exception_check() {
                let a = env.exception_describe();
                info!("a = {:?}", a);
                let b = env.exception_clear();
                info!("b = {:?}", b);
                let c = env.throw_new("java/lang/Exception", "JNI抛出的异常！");
                info!("c = {:?}", c);
            }
        }
        Err(e) => {
            info!("jvm attach_current_thread failed: {:?}", e);
        }
    }
}

pub fn register_natives(jvm: &JavaVM, class_name: &str, methods: &[NativeMethod]) -> jint {
    let mut env: JNIEnv = jvm.get_env().unwrap();
    let jni_version = env.get_version().unwrap();
    let version: jint = jni_version.into();

    info!("JNI Version : {:#?} ", jni_version);

    let clazz = match env.find_class(class_name) {
        Ok(clazz) => clazz,
        Err(e) => {
            info!("java class not found : {:?}", e);
            return JNI_ERR;
        }
    };
    let result = env.register_native_methods(clazz, methods);

    if result.is_ok() {
        info!("register_natives : succeed");
        version
    } else {
        info!("register_natives : failed ");
        JNI_ERR
    }
}
