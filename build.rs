fn main() {
    println!("cargo:rerun-if-changed=assets/SoundDrive.ico");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/SoundDrive.ico");
        res.set("ProductName", "SoundDrive");
        res.set("FileDescription", "SoundDrive Audio Enhancement Console");
        if let Err(err) = res.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}
