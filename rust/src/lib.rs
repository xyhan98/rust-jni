use jni::JNIEnv;
use jni::objects::JClass;
use jni::sys::jint;

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_xyhan98_example_SimpleExample_add(
    _env: JNIEnv,
    _class: JClass,
    num1: jint,
    num2: jint,
) -> jint {
    println!("receive from Java num1: {}, num2: {}", num1, num2);
    num1 + num2
}
