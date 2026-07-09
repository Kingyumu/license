use eframe::egui;
use std::path::PathBuf;

use crate::license_handler::LicenseHandler;
use crate::power_result_handler::PowerResultHandler;

/// 应用程序状态
pub struct App {
    /// Licensed to - 被许可人名称
    licensee_name: String,
    /// 受让人名称
    assignee_name: String,
    /// 有效年数
    years: i32,
    /// 产品编码（逗号分隔）
    product_codes: String,
    /// 高级模式
    advance_mode: bool,
    /// 生成的许可证输出
    license_output: String,
    /// 当前活跃的 Tab (0=Auto, 1=Manual)
    active_tab: usize,
    /// vmoptions 文件路径
    vmoptions_path: String,
    /// 状态消息
    status_message: String,
    /// 状态消息显示计时器
    status_timer: Option<std::time::Instant>,
    /// power.conf 结果
    power_result: String,
    /// vmoptions 模板文本
    vmoptions_template: String,
}

impl Default for App {
    fn default() -> Self {
        let mut rng = rand::thread_rng();
        use rand::Rng;
        let licensee: String = (0..6).map(|_| {
            let idx = rng.gen_range(0..26u8);
            (b'A' + idx) as char
        }).collect();
        let assignee: String = (0..6).map(|_| {
            let idx = rng.gen_range(0..26u8);
            (b'A' + idx) as char
        }).collect();

        let power_result = PowerResultHandler::build().unwrap_or_else(|e| format!("Error: {}", e));

        Self {
            licensee_name: licensee,
            assignee_name: assignee,
            vmoptions_template: "-javaagent:/path/to/ja-netfilter.jar".to_string(),
            years: 50,
            product_codes: String::new(),
            advance_mode: false,
            license_output: "The generated license is here".to_string(),
            active_tab: 0,
            vmoptions_path: String::new(),
            status_message: String::new(),
            status_timer: None,
            power_result,
        }
    }
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    /// 复制文本到剪贴板
    fn copy_to_clipboard(&mut self, text: &str) {
        match arboard::Clipboard::new() {
            Ok(mut clipboard) => {
                if let Err(e) = clipboard.set_text(text.to_string()) {
                    self.show_status(format!("Copy failed: {}", e));
                } else {
                    self.show_status("Copied!".to_string());
                }
            }
            Err(e) => {
                self.show_status(format!("Clipboard unavailable: {}", e));
            }
        }
    }

    /// 显示状态消息（短暂显示）
    fn show_status(&mut self, msg: String) {
        self.status_message = msg;
        self.status_timer = Some(std::time::Instant::now());
    }

    /// 绘制顶部面板
    fn draw_top_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Licensed to");
            ui.add(
                egui::TextEdit::singleline(&mut self.licensee_name)
                    .desired_width(100.0),
            );
            ui.label("/");
            ui.add(
                egui::TextEdit::singleline(&mut self.assignee_name)
                    .desired_width(100.0),
            );
            ui.label("Valid Years");
            ui.add(
                egui::DragValue::new(&mut self.years)
                    .speed(1)
                    .range(1..=50),
            );

            if ui.button("Get").clicked() {
                self.generate_license();
            }
            if ui.button("Copy").clicked() {
                let output = self.license_output.clone();
                self.copy_to_clipboard(&output);
            }

            ui.checkbox(&mut self.advance_mode, "Advance");
        });

        // 产品编码输入（高级模式）
        if self.advance_mode {
            ui.horizontal(|ui| {
                ui.label("Product Codes");
                ui.add(
                    egui::TextEdit::singleline(&mut self.product_codes)
                        .desired_width(400.0)
                        .hint_text("Optional, separated by commas"),
                );
            });
        }
    }

    /// 生成许可证
    fn generate_license(&mut self) {
        let extra_codes: Vec<String> = if self.advance_mode && !self.product_codes.trim().is_empty() {
            self.product_codes
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        } else {
            vec![]
        };

        match LicenseHandler::build(
            &self.licensee_name,
            &self.assignee_name,
            self.years,
            &extra_codes,
        ) {
            Ok(license) => self.license_output = license,
            Err(e) => self.license_output = format!("generate error: {}", e),
        }
    }

    /// 绘制中部输出面板
    fn draw_center_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.license_output.clone())
                        .desired_width(f32::INFINITY)
                        .desired_rows(8)
                        .interactive(false),
                );
            });
    }

    /// 绘制 Auto Config 标签页
    fn draw_auto_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Select vmoptions file from your product install folder and inject it");
        });

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.vmoptions_path)
                    .desired_width(350.0)
                    .hint_text("/path/to/idea.vmoptions"),
            );

            if ui.button("📁 .vmoptions").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("vmoptions", &["vmoptions"])
                    .pick_file()
                {
                    self.vmoptions_path = path.to_string_lossy().to_string();
                }
            }

            if ui.button("Inject").clicked() {
                self.inject_vmoptions();
            }
        });
    }

    /// 注入 vmoptions 文件
    fn inject_vmoptions(&mut self) {
        let vm_path = self.vmoptions_path.trim();
        if vm_path.is_empty() || !std::path::Path::new(vm_path).exists() {
            self.show_status("Vmoptions file not exist, Please choose again!".to_string());
            return;
        }

        let vm_path = PathBuf::from(vm_path);
        let parent = match vm_path.parent() {
            Some(p) => p,
            None => {
                self.show_status("Invalid file path".to_string());
                return;
            }
        };

        let zip_name = "jetbra";
        let zip_full_name = "jetbra.zip";
        let active_jar = "ja-netfilter.jar";

        let target_zip = parent.join(zip_full_name);
        let unzip_folder = parent.join(zip_name);
        let jar_file = unzip_folder.join(active_jar);
        let jar_file_path = jar_file.to_string_lossy().to_string().replace('\\', "/");
        let active_str = format!("\n-javaagent:{}", jar_file_path);

        // 复制并解压 jetbra.zip
        let result = (|| -> Result<(), String> {
            if !target_zip.exists() {
                std::fs::write(&target_zip, crate::resources::JETBRA_ZIP)
                    .map_err(|e| format!("Write zip failed: {}", e))?;
            }
            if !jar_file.exists() {
                let file = std::fs::File::open(&target_zip)
                    .map_err(|e| format!("Open zip failed: {}", e))?;
                let mut archive = zip::ZipArchive::new(file)
                    .map_err(|e| format!("Read zip failed: {}", e))?;
                archive.extract(&unzip_folder)
                    .map_err(|e| format!("Extract zip failed: {}", e))?;
            }
            if target_zip.exists() {
                let _ = std::fs::remove_file(&target_zip);
            }

            // 读取 vmoptions 文件，检查是否已配置
            let content = std::fs::read_to_string(&vm_path)
                .map_err(|e| format!("Read vmoptions failed: {}", e))?;

            let lines: Vec<&str> = content.lines().collect();
            let need_inject = lines.last().map_or(true, |last| !last.ends_with("jetbrains"));

            if need_inject {
                use std::io::Write;
                let mut file = std::fs::OpenOptions::new()
                    .append(true)
                    .open(&vm_path)
                    .map_err(|e| format!("Open vmoptions for append failed: {}", e))?;
                file.write_all(active_str.as_bytes())
                    .map_err(|e| format!("Write vmoptions failed: {}", e))?;
            }

            Ok(())
        })();

        match result {
            Ok(()) => self.show_status("Successful! Go use the certificate now.".to_string()),
            Err(e) => self.show_status(format!("Failed[{}], please try again.", e)),
        }
    }

    /// 绘制 Manual Config 标签页
    fn draw_manual_tab(&mut self, ui: &mut egui::Ui) {
        // 下载部分
        ui.horizontal(|ui| {
            ui.label("Download the zip file and unzip it, add these 3 lines to your vmoptions file");
            if ui.button("Download").clicked() {
                self.download_zip();
            }
            if ui.button("Copy").clicked() {
                let text = self.vmoptions_template.clone();
                self.copy_to_clipboard(&text);
            }
        });

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.vmoptions_template)
                    .desired_width(400.0)
                    .interactive(false),
            );
        });

        ui.add_space(8.0);

        // power.conf 部分
        ui.horizontal(|ui| {
            ui.label("Add one line to the [Result] in your power.conf file if it not exist");
            if ui.button("Copy").clicked() {
                let result = self.power_result.clone();
                self.copy_to_clipboard(&result);
            }
        });

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.power_result)
                    .desired_width(500.0)
                    .interactive(false),
            );
        });
    }

    /// 下载 jetbra.zip 到当前目录
    fn download_zip(&mut self) {
        let result = (|| -> Result<(), String> {
            let target = std::env::current_dir()
                .map_err(|e| format!("Get current dir failed: {}", e))?
                .join("jetbra.zip");
            let unzip_folder = std::env::current_dir()
                .map_err(|e| format!("Get current dir failed: {}", e))?
                .join("jetbra");
            let jar_file = unzip_folder.join("ja-netfilter.jar");

            if !target.exists() {
                std::fs::write(&target, crate::resources::JETBRA_ZIP)
                    .map_err(|e| format!("Write zip failed: {}", e))?;
            }
            if !jar_file.exists() {
                let file = std::fs::File::open(&target)
                    .map_err(|e| format!("Open zip failed: {}", e))?;
                let mut archive = zip::ZipArchive::new(file)
                    .map_err(|e| format!("Read zip failed: {}", e))?;
                archive.extract(&unzip_folder)
                    .map_err(|e| format!("Extract zip failed: {}", e))?;
            }
            if target.exists() {
                let _ = std::fs::remove_file(&target);
            }
            Ok(())
        })();

        match result {
            Ok(()) => self.show_status("Downloaded to current directory".to_string()),
            Err(e) => self.show_status(format!("Failed[{}], please try again.", e)),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 检查状态消息超时 (1.5秒后清除)
        if let Some(timer) = self.status_timer {
            if timer.elapsed() > std::time::Duration::from_millis(1500) {
                self.status_message.clear();
                self.status_timer = None;
            }
            ctx.request_repaint(); // 持续刷新以更新状态消息
        }

        // 顶部面板
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.add_space(4.0);
            self.draw_top_panel(ui);
            ui.add_space(4.0);
        });

        // 底部面板 (Tab + Footer)
        egui::TopBottomPanel::bottom("bottom_panel")
            .min_height(180.0)
            .show(ctx, |ui| {
                // Tab 栏
                ui.horizontal(|ui| {
                    let auto_label = "Auto Config";
                    let manual_label = "Manual Config";

                    if ui
                        .selectable_label(self.active_tab == 0, auto_label)
                        .clicked()
                    {
                        self.active_tab = 0;
                    }
                    if ui
                        .selectable_label(self.active_tab == 1, manual_label)
                        .clicked()
                    {
                        self.active_tab = 1;
                    }
                });

                ui.separator();

                // Tab 内容
                match self.active_tab {
                    0 => self.draw_auto_tab(ui),
                    1 => self.draw_manual_tab(ui),
                    _ => {}
                }

                ui.add_space(4.0);

                // Footer
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Build by Leichengjie")
                            .small()
                            .weak(),
                    );
                });

                // 状态消息
                if !self.status_message.is_empty() {
                    ui.add_space(2.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(&self.status_message)
                                .color(egui::Color32::from_rgb(100, 200, 100)),
                        );
                    });
                }
            });

        // 中部面板 (许可证输出)
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Jetbrains Licenses");
            ui.separator();
            self.draw_center_panel(ui);
        });
    }
}
