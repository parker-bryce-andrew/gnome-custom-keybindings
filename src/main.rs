fn main() {
    println!("{:#?}", gnome_custom_keybindings::get_bindings());
    // println!("{:#?}", gnome_custom_keybindings::determine_next_path());

    let test =
        gnome_custom_keybindings::add_binding("<Shift><Super>w", "gnome-terminal", "testing2");

    println!("{test:?}");
}
