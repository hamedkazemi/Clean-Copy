fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=install/windows/clean-copy.ico");
        winresource::WindowsResource::new()
            .set_icon("install/windows/clean-copy.ico")
            .set("ProductName", "Clean Copy")
            .set("FileDescription", "Clean Copy")
            .compile()
            .expect("compile Windows icon resource");
    }
}
