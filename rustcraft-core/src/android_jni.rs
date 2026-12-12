use jni::objects::JClass;
use jni::sys::jstring;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_dev_rustcraft_RustEngine_status(
    mut env: JNIEnv, _class: JClass
) -> jstring {
    env.new_string(crate::engine_status()).expect("JNI string").into_raw()
}
