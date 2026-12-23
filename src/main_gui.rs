use eframe::egui;
use egui::{ScrollArea, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Key, Pos2, Rect, Vec2,};
use std::sync::Arc;


pub fn main() {
  let native_options = eframe::NativeOptions::default();
  eframe::run_native("My egui App", native_options, Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))));
}

#[derive(Default)]
struct MyEguiApp {
  text: String,
  adv: f32,
  lineh: f32,
}

impl MyEguiApp {
  fn new(cc: &eframe::CreationContext<'_>) -> Self {
    //env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("dejavu".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/DejaVuSansMono.ttf"))));
    fonts.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "dejavu".into());
    cc.egui_ctx.set_fonts(fonts);
    Self::default()
  }
  fn keys(&mut self, ctx: &egui::Context) {
    let mut key_pressed = false;
    let mut key_down = false;
    let mut key_released = false;
    let mut quit = false;
    let mut key_modifiers = String::default();
    ctx.input(|i|{
      for ev in &i.events {
        if let egui::Event::Key { key,pressed,modifiers,..} = ev {
          if *key==Key::A { key_pressed = *pressed; key_modifiers = format!("{:?}", modifiers); }
          else if *key==Key::Q { quit = true; }
        }
        // Key::F4, Key::ArrowLeft, etc.
      }
      //pressed = i.key_pressed(Key::A);
      //down = i.key_down(Key::A);
      //released = i.key_released(Key::A);
    });
    if key_pressed {self.text.push_str(&format!("\tPressed:{key_modifiers}"));}
    if quit {self.text.push_str("\tQUIT");}
    //if key_down {self.text.push_str("\tDown");}
    //if key_released {self.text.push_str("\tReleased");}
  }
  fn paint(&mut self, ui:&mut egui::Ui) {
    let avail = ui.max_rect();
    let ppp = ui.ctx().pixels_per_point();
    if self.adv == 0.0 {
      let fid = FontId::monospace(100.0);
      let (a, l) = ui.ctx().fonts_mut(|f| (f.glyph_width(&fid, 'M'), f.row_height(&fid)));
      self.adv = a / 100.0;
      self.lineh = l / 100.0;
    }
  }
}

impl eframe::App for MyEguiApp {
  fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
    egui::CentralPanel::default().show(ui, |ui| {
      ui.heading("Press/Hold/Release example. Press A to test.");
      if ui.button("Clear").clicked() { self.text.clear(); }
      ScrollArea::vertical() .auto_shrink(false) .stick_to_bottom(true) .show(ui, |ui| { ui.label(&self.text); });
      self.keys(ui.ctx());
    });
  }
}

