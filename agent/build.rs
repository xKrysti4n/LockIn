fn main() {
    #[cfg(windows)]
    {
        let ico = std::path::Path::new("../web/public/lockin.ico");
        if ico.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico.to_str().unwrap());
            res.set("ProductName", "LockIn");
            res.set("FileDescription", "LockIn - League of Legends Mobile Companion");
            let _ = res.compile();
        }
    }
}
