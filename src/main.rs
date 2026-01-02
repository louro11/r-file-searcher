use eframe::egui;

struct FileSearcherApp {
    dark_mode: bool,
    filename_search_query: String,
    content_search_query: String,
    target_location_search_query: String,
    results: Vec<String>,
}

impl Default for FileSearcherApp {
    fn default() -> Self {
        Self {
            dark_mode: false,
            filename_search_query: String::new(),
            content_search_query: String::new(),
            target_location_search_query: String::new(),
            results: Vec::new(),
        }
    }
}

impl eframe::App for FileSearcherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        //TOP MENU BAR

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {

                ui.menu_button("File", |ui| {
                    if ui.button("Export results").clicked() {
                        println!("Export results clicked");
                        ui.close_menu();
                    }
                    if ui.button("Exit").clicked() {
                        std::process::exit(0);
                    }
                });

                // ui.menu_button("Edit", |ui| {
                //     ui.button("Find (Ctrl+F)");
                //     ui.button("Select All (Ctrl+A)");
                //     ui.button("Copy (Ctrl+C)");
                //     ui.button("Cut (Ctrl+X)");
                //     ui.button("Paste (Ctrl+V)");
                //     ui.button("Delete (Del)");
                //     ui.button("Rename (F2)");
                // });

                ui.menu_button("Preferences", |ui| {
                    ui.button("Search Options"); //must include creation and modifited date filters
                    //ui.button("File Hashing Options"); include this in search export options
                    ui.button("Export Options");
                });

                ui.menu_button("Window", |ui| {
                    if ui.button("Toggle Dark Mode").clicked() {
                self.dark_mode = !self.dark_mode;

                // Apply dark or light visuals
                    if self.dark_mode {
                        ctx.set_visuals(egui::Visuals::dark());
                    } else {
                        ctx.set_visuals(egui::Visuals::light());
                    }
                    ui.close_menu();
                }
                });

                ui.menu_button("Help", |ui| {
                    ui.button("About");
                });
            });
        });

        let label_width = 100.0; // width of the shortest label

        egui::TopBottomPanel::top("search_panel").resizable(true).default_height(60.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.allocate_ui(egui::vec2(label_width, 0.0), |ui| {
                    ui.label("File name search: ");
                });
                ui.add(egui::TextEdit::singleline(&mut self.filename_search_query).desired_width(ui.available_width()));
            });

            // Row 2
            ui.horizontal(|ui| {
                ui.allocate_ui(egui::vec2(label_width, 0.0), |ui| {
                    ui.label("Content search:   ");
                });
                ui.add(egui::TextEdit::singleline(&mut self.content_search_query).desired_width(ui.available_width()));
            });

            // Row 3
            ui.horizontal(|ui| {
                ui.allocate_ui(egui::vec2(label_width, 0.0), |ui| {
                    ui.label("Search location:   ");
                });
                ui.add(egui::TextEdit::singleline(&mut self.target_location_search_query).desired_width(ui.available_width()));
            });
            ui.horizontal(|ui| {

                if ui.button("Start").clicked() {
                    println!("Start clicked");
                }
                if ui.button("Stop").clicked() {
                    println!("Stop clicked");
                }
            });
        });


        egui::CentralPanel::default().show(ctx, |ui| {

            

            ui.label("File Preview Area");
            // Here you can add a text area or other widgets to preview the selected file's content
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.label("Status: Ready");
        });

    }
}


fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions { 
        ..Default::default()
    };

    eframe::run_native(
        "Rust File Searcher",
        options,
        Box::new(|_cc| Box::new(FileSearcherApp::default())),
    )
}