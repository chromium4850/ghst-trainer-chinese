//! Offline rendering check; does not attach to a game.
use leonida_menu::{gdi::Gdi, model::*, paint};

struct Preview;
impl Backend for Preview {
    fn value(&self, _: Id) -> Value { Value::None }
    fn set(&mut self, _: Id, _: Value) -> Result<Option<String>, String> { Ok(None) }
    fn available(&self, _: Id) -> Result<(), String> { Ok(()) }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args().nth(1).expect("preview directory");
    std::fs::create_dir_all(&directory)?;
    let fonts = paint::Fonts::new(&Gdi, 1.0);
    let mut backend = Preview;
    let mut menu = Menu::new(leonida_menu::tree::pages(), 10);
    menu.handle(Input::Toggle, &mut backend);
    for index in 0..9 {
        let view = menu.view(&backend);
        let layers = paint::paint(&view, &fonts);
        let pixels = layers.over([20, 25, 30, 255]);
        paint::write_png(
            &std::path::Path::new(&directory).join(format!("page-{index}.png")),
            layers.width, layers.height, &pixels,
        )?;
        menu.handle(Input::TabNext, &mut backend);
    }
    Ok(())
}
