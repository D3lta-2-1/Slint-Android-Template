use std::error::Error;

slint::include_modules!();

pub fn entrypoint() -> Result<(), Box<dyn Error>> {
    let app = App::new()?;
    app.run()?;
    Ok(())
}
