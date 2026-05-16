fn main() {
    // .proto を変更したら再生成する
    println!("cargo:rerun-if-changed=proto/spot_solution.proto");
    prost_build::compile_protos(&["proto/spot_solution.proto"], &["proto/"])
        .expect("failed to compile spot_solution.proto");
}
