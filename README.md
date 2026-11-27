# Finora Dashboard

Dashboard keuangan harian desktop berbasis Rust dan GPUI. Data pada aplikasi ini sepenuhnya dummy untuk keperluan pengujian tampilan.

## Build melalui GitHub Actions

Push proyek ini ke GitHub. Workflow di `.github/workflows/main.yml` akan berjalan pada Windows, membangun executable release, lalu menyediakannya di bagian **Artifacts** dengan nama `finora-dashboard-windows`.

Workflow juga dapat dijalankan manual melalui tab **Actions** lalu pilih **Run workflow**. Rust hanya dipasang pada runner GitHub Actions, bukan pada komputer lokal Anda.
