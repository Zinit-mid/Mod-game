# ModForge Studio

Ứng dụng quản lý & tạo mod game cá nhân (Windows x64, kiến trúc lõi Rust sẵn sàng mở rộng Android).

## Tính năng nổi bật
- **Cài đặt 1-Click (.exe)**: Tải file cài đặt Windows trực tiếp từ mục **Releases** trên GitHub — **không cần cài Node.js, Rust hay chạy PowerShell**.
- **Chế độ tự cập nhật App**: Nút **Kiểm tra cập nhật App** ngay trong giao diện tự kiểm tra bản phát hành mới từ `Zinit-mid/Mod-game`, tải bộ cài `.exe` và mở cập nhật trực tiếp.
- **Tự động tải thư viện cần thiết (1-Click)**: Tự kiểm tra và tải/cài đặt **RE-UE4SS** + thư mục `~mods` trực tiếp vào thư mục game **Remnant: From the Ashes** không cần tải tay.
- **Remnant: From the Ashes (Hoàn chỉnh)**:
  - **Save World Analyzer**: Đọc `save_0.sav` + đối chiếu `profile.sav`, phân tách Campaign vs Adventure Mode và tô sáng đồ hiếm **CHƯA CÓ — NÊN LẤY**.
  - **Trình tạo Mod Tài nguyên UE4SS (Lua)**: Chỉnh hệ số Scrap, Iron, Lumenite, XP + Auto-Loot, tự tạo/xóa `enabled.txt` khi bật/tắt mod.
  - **Đồng bộ lại Mod 1-Click (`Migrate`)** khi game cập nhật + **Backup & Khôi phục Save 1-Click**.

## Tải về sử dụng (Không cần PowerShell)
1. Vào trang **Releases**: https://github.com/Zinit-mid/Mod-game/releases
2. Tải file `ModForge Studio_0.1.0_x64-setup.exe` (hoặc `.msi`) và nhấp đúp để cài đặt.
3. Mở app -> chọn thư mục game Remnant -> bấm **Tự tải & cài** cho RE-UE4SS nếu thiếu -> dùng ngay!
