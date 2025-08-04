fn main() {
    // slint building script to compile the UI files
    // on JetBrains IDEs, the solution needs to be rebuilt in order to see slint generated rust code
    slint_build::compile("ui/main.slint").unwrap();
}