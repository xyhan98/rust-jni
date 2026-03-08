fn main() {
    prost_build::compile_protos(&["../src/main/proto/person.proto"], &["../src/main/proto/"])
        .unwrap();
}
