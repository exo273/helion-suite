// Keep existing profiles shared with older installations. Never merge two profiles.
pub fn connect() {
    use gtk::glib;
    for root in [
        glib::user_data_dir(),
        glib::user_config_dir(),
        glib::user_cache_dir(),
    ] {
        let old = root.join("meridian-slides");
        let new = root.join("helion-slides");
        if old.is_dir() && !new.exists() {
            if let Err(err) = std::os::unix::fs::symlink(old, &new) {
                if !new.is_dir() {
                    eprintln!("{}: {err}", new.display());
                    std::process::exit(1);
                }
            }
        }
    }
}
