use crate::lunar::*;
use egui::{pos2, vec2, Align2, Color32, FontId, Sense, Stroke};

const INK: Color32 = Color32::from_rgb(34, 34, 34);
const GREY: Color32 = Color32::from_rgb(140, 140, 140);
const RED: Color32 = Color32::from_rgb(192, 57, 43);
const SEL: Color32 = Color32::from_rgb(238, 238, 238);
const WEEK: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
const DOW: [&str; 7] = ["Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy", "Chủ nhật"];

pub struct CalApp { y: i32, m: i32, sel: i32, today: i32 }

impl CalApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup(&cc.egui_ctx);
        let today = today_jd();
        let (_, m, y) = jd_to_date(today);
        Self { y, m, sel: today, today }
    }
    fn shift(&mut self, d: i32) {
        self.m += d;
        if self.m < 1 { self.m = 12; self.y -= 1; }
        if self.m > 12 { self.m = 1; self.y += 1; }
    }
}

fn setup(ctx: &egui::Context) {
    // Ưu tiên font hệ thống (có đủ dấu tiếng Việt); không có thì dùng font mặc định của egui.
    for p in ["/system/fonts/Roboto-Regular.ttf", "/system/fonts/MiSans-Regular.ttf", "/system/fonts/NotoSans-Regular.ttf", "/system/fonts/DroidSans.ttf"] {
        if let Ok(bytes) = std::fs::read(p) {
            let mut f = egui::FontDefinitions::default();
            f.font_data.insert("sys".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            f.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "sys".into());
            ctx.set_fonts(f);
            break;
        }
    }
    ctx.set_visuals(egui::Visuals::light());
    ctx.set_zoom_factor(1.15);
}

impl eframe::App for CalApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // Thanh thao tác cố định sát đáy màn hình, tách khỏi vùng camera đục lỗ.
        egui::TopBottomPanel::bottom("calendar_actions")
            .frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(12, 8)))
            .show(ctx, |ui| {
                let button_width = ((ui.available_width() - 16.0) / 3.0).max(72.0);
                ui.horizontal(|ui| {
                    if ui.add_sized(vec2(button_width, 46.0), egui::Button::new("‹ Trước")).clicked() {
                        self.shift(-1);
                    }
                    if ui.add_sized(vec2(button_width, 46.0), egui::Button::new("Hôm nay")).clicked() {
                        let (_, m, y) = jd_to_date(self.today);
                        self.y = y; self.m = m; self.sel = self.today;
                    }
                    if ui.add_sized(vec2(button_width, 46.0), egui::Button::new("Sau ›")).clicked() {
                        self.shift(1);
                    }
                });
            });

        let frame = egui::Frame::new().fill(Color32::WHITE).inner_margin(egui::Margin::same(12));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                // Chừa vùng an toàn phía trên để tránh camera đục lỗ và thanh trạng thái.
                ui.add_space(38.0);

                // Tiêu đề chỉ hiển thị thông tin; các nút điều hướng được chuyển xuống cuối màn hình.
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(format!("Tháng {} · {}", self.m, self.y)).size(21.0).strong().color(INK));
                });
                ui.add_space(14.0);

                let cw = ui.available_width() / 7.0;
                let ch = cw * 1.15;
                ui.horizontal(|ui| {
                    for (i, n) in WEEK.iter().enumerate() {
                        let (r, _) = ui.allocate_exact_size(vec2(cw, 26.0), Sense::hover());
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, n, FontId::proportional(13.0), if i == 6 { RED } else { GREY });
                    }
                });

                let first = jd_from_date(1, self.m, self.y);
                let (nm, ny) = if self.m == 12 { (1, self.y + 1) } else { (self.m + 1, self.y) };
                let dim = (jd_from_date(1, nm, ny) - first) as usize;
                let off = (first.rem_euclid(7)) as usize; // JD % 7: 0 = Thứ Hai
                let rows = (off + dim + 6) / 7;
                for r in 0..rows {
                    ui.horizontal(|ui| {
                        for c in 0..7 {
                            let idx = r * 7 + c;
                            let (rect, resp) = ui.allocate_exact_size(vec2(cw, ch), Sense::click());
                            if idx < off || idx >= off + dim { continue; }
                            let jd = first + (idx - off) as i32;
                            let l = solar_to_lunar(jd);
                            if resp.clicked() { self.sel = jd; }
                            let p = ui.painter();
                            if jd == self.sel { p.rect_filled(rect.shrink(2.0), 10.0, SEL); }
                            if jd == self.today { p.rect_stroke(rect.shrink(2.0), 10.0, Stroke::new(1.5, INK), egui::StrokeKind::Inside); }
                            let special = l.day == 1 || l.day == 15;
                            let (dd, _, _) = jd_to_date(jd);
                            let c0 = rect.center();
                            p.text(pos2(c0.x, c0.y - 7.0), Align2::CENTER_CENTER, dd.to_string(), FontId::proportional(17.0), if c == 6 { RED } else { INK });
                            let sub = if l.day == 1 { format!("1/{}", l.month) } else { l.day.to_string() };
                            p.text(pos2(c0.x, c0.y + 12.0), Align2::CENTER_CENTER, sub, FontId::proportional(11.0), if special { RED } else { GREY });
                        }
                    });
                }

                // Chi tiết ngày đang chọn
                ui.add_space(16.0);
                let (dd, mm, yy) = jd_to_date(self.sel);
                let l = solar_to_lunar(self.sel);
                let nhuan = if l.leap { " nhuận" } else { "" };
                ui.label(egui::RichText::new(format!("{}, {:02}/{:02}/{}", DOW[self.sel.rem_euclid(7) as usize], dd, mm, yy)).size(18.0).color(INK));
                ui.add_space(4.0);
                let tag = match l.day { 1 => " · Mùng 1", 15 => " · Rằm", _ => "" };
                ui.label(egui::RichText::new(format!("Âm lịch: {} tháng {}{} (tháng {}) năm {}{}", l.day, month_name(l.month), nhuan, l.month, can_chi_year(l.year), tag)).color(if tag.is_empty() { GREY } else { RED }));
                ui.label(egui::RichText::new(format!("Ngày {}", can_chi_day(self.sel))).color(GREY));

                ui.add_space(14.0);
                let next = jd_of_ms(next_reminder(now_ms()));
                let (nd, nmn, ny2) = jd_to_date(next);
                ui.label(egui::RichText::new(format!("Thông báo kế tiếp: {:02}/{:02}/{} lúc 07:00", nd, nmn, ny2)).size(12.0).color(GREY));

                ui.add_space(14.0);
                ui.collapsing("Thiết lập cho Xiaomi HyperOS (để thông báo không bị chặn)", |ui| {
                    for s in [
                        "1. Cho phép Thông báo cho ứng dụng.",
                        "2. Bật Tự khởi động (Autostart).",
                        "3. Tiết kiệm pin → Không hạn chế.",
                        "4. Mở Đa nhiệm, nhấn giữ thẻ ứng dụng → Khóa.",
                    ] { ui.label(egui::RichText::new(s).size(13.0).color(GREY)); }
                    ui.add_space(6.0);
                    if ui.button("Mở cài đặt Tự khởi động").clicked() { open_settings(); }
                });

                ui.add_space(24.0);
            });
        });
    }
}

#[cfg(target_os = "android")]
fn open_settings() {
    let ctx = ndk_context::android_context();
    let Ok(vm) = (unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }) else { return };
    let Ok(mut env) = vm.attach_current_thread() else { return };
    let act = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
    let _ = env.call_method(&act, "openXiaomiSettings", "()V", &[]);
    let _ = env.exception_clear();
}
#[cfg(not(target_os = "android"))]
fn open_settings() {}
