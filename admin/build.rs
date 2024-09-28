fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_client(true)
        .build_server(false)
        .out_dir("src/wcferry/lib")
        .compile_protos(&["src/wcferry/lib/wcf.proto", "src/wcferry/lib/roomdata.proto"], &["."])
        .expect("failed to compile protos");
    Ok(())
}