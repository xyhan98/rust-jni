use jni::JNIEnv;
use jni::objects::{JByteArray, JClass};
use jni::sys::{jbyteArray, jint};
use prost::Message;
use std::ptr;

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

pub mod example {
    include!(concat!(env!("OUT_DIR"), "/example.rs"));
}

use example::{Person, ProcessedPerson};

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_xyhan98_example_ProtoExample_nativeProcess(
    env: JNIEnv,
    _class: JClass,
    person_data: JByteArray,
) -> jbyteArray {
    let input_bytes = match env.convert_byte_array(&person_data) {
        Ok(vec) => vec,
        Err(e) => {
            eprintln!("[Rust]: Cannot convert JByteArray to Vec<u8>: {}", e);
            return ptr::null_mut();
        }
    };

    let person = match Person::decode(&input_bytes[..]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[Rust]: Failed to decode Person protobuf: {}", e);
            return ptr::null_mut();
        }
    };

    println!("=== [Rust] received person ===\n");
    println!("{:?}", person);

    let mut modified_person = person.clone();
    modified_person.name = format!("{} Bob", person.name);
    modified_person.id += 9;
    modified_person.email = person.email.to_uppercase();
    modified_person.phone = person.phone.chars().rev().collect();

    println!("\n=== [Rust] modified person ===\n");
    println!("{:?}", modified_person);

    let processed_person = ProcessedPerson {
        original: Some(person),
        modified: Some(modified_person),
        message: "processed successfully".to_string(),
    };

    let mut output_bytes = Vec::new();
    if let Err(e) = processed_person.encode(&mut output_bytes) {
        eprintln!("[Rust]: Failed to encode ProcessedPerson: {}", e);
        return ptr::null_mut();
    }

    match env.byte_array_from_slice(&output_bytes) {
        Ok(java_array) => java_array.as_raw(),
        Err(e) => {
            eprintln!("[Rust]: Failed to create jbyteArray: {}", e);
            ptr::null_mut()
        }
    }
}
