#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gpui::{
    App, Bounds, Context, Render, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui::prelude::*;
use gpui_platform::application;

const CANVAS: u32 = 0xF5F7FB;
const SURFACE: u32 = 0xFFFFFF;
const INK: u32 = 0x172033;
const MUTED: u32 = 0x73809A;
const BLUE: u32 = 0x3768E5;
const GREEN: u32 = 0x159A74;
const RED: u32 = 0xDE5A67;
const BORDER: u32 = 0xE7EBF3;

struct FinanceDashboard;

impl Render for FinanceDashboard {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(CANVAS))
            .text_color(rgb(INK))
            .font_family("Segoe UI")
            .flex()
            .child(sidebar())
            .child(
                div()
                    .flex_1()
                    .p_8()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(header())
                    .child(summary_cards())
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .gap_6()
                            .child(cashflow_panel())
                            .child(budget_panel()),
                    )
                    .child(recent_transactions()),
            )
    }
}

fn sidebar() -> impl IntoElement {
    div()
        .w(px(238.))
        .h_full()
        .p_6()
        .bg(rgb(0x10213D))
        .text_color(rgb(0xE7EEFF))
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .mb_10()
                .child(div().size_8().rounded_lg().bg(rgb(0x68D2B1)).flex().items_center().justify_center().text_color(rgb(0x10213D)).font_weight(gpui::FontWeight::BOLD).child("ƒ"))
                .child(div().text_xl().font_weight(gpui::FontWeight::BOLD).child("finora")),
        )
        .child(nav_item("▦", "Ringkasan", true))
        .child(nav_item("↕", "Transaksi", false))
        .child(nav_item("◒", "Anggaran", false))
        .child(nav_item("◔", "Laporan", false))
        .child(div().flex_1())
        .child(
            div()
                .p_4()
                .rounded_lg()
                .bg(rgb(0x193057))
                .flex()
                .flex_col()
                .gap_2()
                .child(div().text_sm().text_color(rgb(0xA7B5D0)).child("Sisa anggaran bulan ini"))
                .child(div().text_lg().font_weight(gpui::FontWeight::BOLD).child("Rp 2.840.000"))
                .child(div().h(px(5.)).rounded_full().bg(rgb(0x29446E)).child(div().h_full().w(px(108.)).rounded_full().bg(rgb(0x68D2B1))))
                .child(div().text_xs().text_color(rgb(0xA7B5D0)).child("68% telah digunakan")),
        )
        .child(div().mt_6().pt_5().border_t_1().border_color(rgb(0x29405F)).text_sm().text_color(rgb(0xA7B5D0)).child("⚙  Pengaturan"))
}

fn nav_item(icon: &str, label: &str, active: bool) -> impl IntoElement {
    div()
        .h(px(46.))
        .px_3()
        .rounded_md()
        .flex()
        .items_center()
        .gap_3()
        .text_sm()
        .when(active, |item| item.bg(rgb(0x24436E)).text_color(rgb(0xFFFFFF)).font_weight(gpui::FontWeight::MEDIUM))
        .when(!active, |item| item.text_color(rgb(0xB9C6DD)))
        .child(div().w(px(18.)).text_center().child(icon.to_string()))
        .child(label.to_string())
}

fn header() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_2xl().font_weight(gpui::FontWeight::BOLD).child("Selamat pagi, Dimas"))
                .child(div().text_sm().text_color(rgb(MUTED)).child("Sabtu, 28 November 2026 · Ikhtisar keuangan harian")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(div().px_4().py_2().rounded_md().bg(rgb(SURFACE)).border_1().border_color(rgb(BORDER)).text_sm().child("November 2026  ▾"))
                .child(div().size_10().rounded_full().bg(rgb(0xD9E5FF)).text_color(rgb(BLUE)).flex().items_center().justify_center().font_weight(gpui::FontWeight::BOLD).child("D")),
        )
}

fn summary_cards() -> impl IntoElement {
    div()
        .flex()
        .gap_5()
        .child(metric_card("Saldo saat ini", "Rp 8.750.000", "+12,4%", BLUE, "◌"))
        .child(metric_card("Pemasukan bulan ini", "Rp 12.500.000", "+8,2%", GREEN, "↗"))
        .child(metric_card("Pengeluaran bulan ini", "Rp 5.660.000", "-4,6%", RED, "↘"))
}

fn metric_card(title: &str, value: &str, delta: &str, color: u32, icon: &str) -> impl IntoElement {
    div()
        .flex_1()
        .p_5()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .flex()
        .flex_col()
        .gap_3()
        .child(div().flex().justify_between().items_center().child(div().text_sm().text_color(rgb(MUTED)).child(title.to_string())).child(div().size_8().rounded_md().bg(rgb(color)).text_color(rgb(SURFACE)).flex().items_center().justify_center().child(icon.to_string())))
        .child(div().text_xl().font_weight(gpui::FontWeight::BOLD).child(value.to_string()))
        .child(div().text_xs().text_color(rgb(color)).font_weight(gpui::FontWeight::MEDIUM).child(format!("{delta} dibanding bulan lalu")))
}

fn cashflow_panel() -> impl IntoElement {
    let days = [(42., "Sen"), (65., "Sel"), (52., "Rab"), (86., "Kam"), (68., "Jum"), (95., "Sab"), (58., "Min")];
    div()
        .flex_1()
        .p_6()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .flex()
        .flex_col()
        .child(panel_title("Arus kas mingguan", "Pemasukan vs pengeluaran"))
        .child(
            div()
                .mt_4()
                .flex_1()
                .flex()
                .items_end()
                .justify_around()
                .gap_3()
                .children(days.into_iter().map(|(height, label)| {
                    div().flex_1().h_full().flex().flex_col().justify_end().items_center().gap_2()
                        .child(div().w_full().h(px(height)).rounded_t_md().bg(rgb(BLUE)))
                        .child(div().text_xs().text_color(rgb(MUTED)).child(label))
                })),
        )
        .child(div().mt_4().pt_4().border_t_1().border_color(rgb(BORDER)).flex().gap_5().text_xs().text_color(rgb(MUTED)).child(div().flex().items_center().gap_2().child(dot(BLUE)).child("Pemasukan")).child(div().flex().items_center().gap_2().child(dot(0xBFD0FA)).child("Pengeluaran")))
}

fn budget_panel() -> impl IntoElement {
    div()
        .w(px(310.))
        .p_6()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .flex()
        .flex_col()
        .gap_5()
        .child(panel_title("Anggaran kategori", "November 2026"))
        .child(budget_row("Makan & minum", "Rp 1.240.000", 76., RED))
        .child(budget_row("Transportasi", "Rp 540.000", 54., BLUE))
        .child(budget_row("Belanja", "Rp 880.000", 64., 0xA56EE8))
        .child(budget_row("Hiburan", "Rp 300.000", 30., GREEN))
        .child(div().mt_auto().text_sm().text_color(rgb(BLUE)).font_weight(gpui::FontWeight::MEDIUM).child("Lihat semua anggaran  →"))
}

fn panel_title(title: &str, subtitle: &str) -> impl IntoElement {
    div().flex().justify_between().items_start().child(div().flex().flex_col().gap_1().child(div().text_lg().font_weight(gpui::FontWeight::BOLD).child(title.to_string())).child(div().text_xs().text_color(rgb(MUTED)).child(subtitle.to_string()))).child(div().text_color(rgb(MUTED)).child("•••"))
}

fn budget_row(name: &str, amount: &str, percentage: f32, color: u32) -> impl IntoElement {
    div().flex().flex_col().gap_2().child(div().flex().justify_between().text_sm().child(name.to_string()).child(div().text_color(rgb(MUTED)).child(amount.to_string()))).child(div().h(px(7.)).rounded_full().bg(rgb(0xEEF1F6)).child(div().h_full().w(px(percentage * 2.1)).rounded_full().bg(rgb(color))))
}

fn recent_transactions() -> impl IntoElement {
    div()
        .p_6()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .child(div().mb_4().flex().justify_between().items_center().child(div().text_lg().font_weight(gpui::FontWeight::BOLD).child("Transaksi terbaru")).child(div().text_sm().text_color(rgb(BLUE)).font_weight(gpui::FontWeight::MEDIUM).child("Lihat semua")))
        .child(transaction("☕", "Kopi Kenangan", "Makan & minum · Hari ini, 08.42", "- Rp 32.000", RED, 0xFFF1EE))
        .child(transaction("↙", "Gaji November", "Pemasukan · Kemarin, 09.00", "+ Rp 10.000.000", GREEN, 0xE7F8F2))
        .child(transaction("▣", "Tokopedia", "Belanja · 27 Nov, 19.15", "- Rp 185.000", RED, 0xF0ECFF))
}

fn transaction(icon: &str, title: &str, detail: &str, amount: &str, amount_color: u32, icon_bg: u32) -> impl IntoElement {
    div().py_3().border_t_1().border_color(rgb(BORDER)).flex().items_center().justify_between().child(div().flex().items_center().gap_3().child(div().size_9().rounded_md().bg(rgb(icon_bg)).text_color(rgb(BLUE)).flex().items_center().justify_center().child(icon.to_string())).child(div().flex().flex_col().gap_1().child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).child(title.to_string())).child(div().text_xs().text_color(rgb(MUTED)).child(detail.to_string())))).child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(rgb(amount_color)).child(amount.to_string()))
}

fn dot(color: u32) -> impl IntoElement {
    div().size(px(7.)).rounded_full().bg(rgb(color))
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| FinanceDashboard),
        )
        .expect("failed to create dashboard window");
        cx.activate(true);
    });
}
