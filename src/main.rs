use eframe::egui ;
use serde_json::Value;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
struct SensorReading {
    chip: String,
    feature: String,
    value: f64,
    is_fan: bool,
}

fn read_sensors() -> Result<Vec<SensorReading>, String> {
    let output = Command::new("sensors")
        .arg("-j")
        .output()
        .map_err(|e| format!("Failed to execute 'sensors': {}", e))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    let json: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Error to parse JSON of sensors: {}", e))?;

    let mut readings = Vec::new();

    if let Some(chips) = json.as_object() {
        for (chip_name, chip_data) in chips {
            if let Some(features) = chip_data.as_object() {
                for (feature_name, feature_data) in features {
                    if feature_name == "Adapter" {
                        continue;
                    }
                    if let Some(subfeatures) = feature_data.as_object() {
                        for (sub_name, sub_val) in subfeatures {
                            if let Some(val) = sub_val.as_f64() {
                                if sub_name.starts_with("temp") && sub_name.ends_with("_input") {
                                    readings.push(SensorReading {
                                        chip: chip_name.clone(),
                                        feature: feature_name.clone(),
                                        value: val,
                                        is_fan: false,
                                    });
                                } else if sub_name.starts_with("fan") && sub_name.ends_with("_input") {
                                    readings.push(SensorReading {
                                        chip: chip_name.clone(),
                                        feature: feature_name.clone(),
                                        value: val,
                                        is_fan: true,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(readings)
}

struct SensorsApp {
    readings: Arc<Mutex<Result<Vec<SensorReading>, String>>>,
}

impl SensorsApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let readings = Arc::new(Mutex::new(read_sensors()));
        let readings_clone = Arc::clone(&readings);
        let ctx = cc.egui_ctx.clone();

        // Thread em segundo plano para atualização em tempo real (1s)
        thread::spawn(move || loop {
            thread::sleep(Duration::from_secs(1));
            let new_data = read_sensors();
            if let Ok(mut guard) = readings_clone.lock() {
                *guard = new_data;
            }
            ctx.request_repaint();
        });

        Self { readings }
    }
}

impl eframe::App for SensorsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Monitor Sensors (lm_sensors)");
            ui.add_space(8.0);

            let guard = self.readings.lock().unwrap();
            match &*guard {
                Err(err) => {
                    ui.colored_label(egui::Color32::RED, err);
                }
                Ok(items) => {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        // Seção de Ventoinhas (FANs)
                        ui.strong("System Fans (RPM)");
                        ui.separator();
                        let fans: Vec<_> = items.iter().filter(|r| r.is_fan).collect();
                        if fans.is_empty() {
                            ui.label("System fan not detected.");
                        } else {
                            for fan in fans {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{} ({}):", fan.feature, fan.chip));
                                    // Barra normalizada considerando 3000 RPM como escala padrão
                                    let ratio = (fan.value / 3000.0).clamp(0.0, 1.0) as f32;
                                    let bar = egui::ProgressBar::new(ratio)
                                        .text(format!("{:.0} RPM", fan.value))
                                        .fill(egui::Color32::from_rgb(56, 142, 60));
                                    ui.add(bar);
                                });
                            }
                        }

                        ui.add_space(16.0);

                        // Seção de Temperaturas
                        ui.strong("Temperature (°C)");
                        ui.separator();
                        let temps: Vec<_> = items.iter().filter(|r| !r.is_fan).collect();
                        if temps.is_empty() {
                            ui.label("Temperature sensor not detected.");
                        } else {
                            for temp in temps {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{} ({}):", temp.feature, temp.chip));
                                    // Barra normalizada entre 20°C e 100°C com alerta de cor
                                    let ratio = ((temp.value - 20.0) / 80.0).clamp(0.0, 1.0) as f32;
                                    let color = if temp.value >= 80.0 {
                                        egui::Color32::from_rgb(211, 47, 47) // Vermelho
                                    } else if temp.value >= 65.0 {
                                        egui::Color32::from_rgb(245, 124, 0) // Laranja
                                    } else {
                                        egui::Color32::from_rgb(25, 118, 210) // Azul
                                    };

                                    let bar = egui::ProgressBar::new(ratio)
                                        .text(format!("{:.1} °C", temp.value))
                                        .fill(color);
                                    ui.add(bar);
                                });
                            }
                        }
                    });
                }
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Sensors Monitor",
        options,
        Box::new(|cc| Ok(Box::new(SensorsApp::new(cc)))),
    )
}
