pub mod algorithms;
pub mod envs;

use eframe::egui;
use egui_plot::{BoxElem, BoxPlot, BoxSpread, Legend, Plot, PlotPoints, Polygon};

use crate::{
    algorithms::incremental_sample_average::incremental_sample_average,
    envs::k_armed_bandit::{
        KArmedBanditEnv, non_stationary::NonStationaryBandit, stationary::StationaryBandit,
    },
};

fn main() {
    let mut env = StationaryBandit::<10>::new();
    // incremental_sample_average(&mut StationaryBandit::<10>::new(), 0.1);
    // println!();
    // incremental_sample_average(&mut NonStationaryBandit::<10, 300>::new(), 0.1);

    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))),
    );
}

#[derive(Default)]
struct MyEguiApp {}

impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_global_style.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        Self::default()
    }
}

impl eframe::App for MyEguiApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let screen_rect = ui.max_rect();

        Plot::new("Box Plot Demo")
            .legend(Legend::default())
            .allow_zoom(egui::Vec2b::new(false, false))
            .allow_drag(egui::Vec2b::new(false, false))
            .allow_scroll(egui::Vec2b::new(false, false))
            .show(ui, |plot_ui| {
                let polygon = Polygon::new(
                    "test",
                    PlotPoints::new(vec![[0.0, 1.0], [1.0, 0.0], [-1.0, 0.0]]),
                );
                plot_ui.polygon(polygon.name("Convex polygon").id("convex_polygon"));
            })
            .response;
    }
}
