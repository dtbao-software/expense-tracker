# Quản lý chi tiêu

Ứng dụng desktop quản lý chi tiêu cá nhân cho Windows: lịch tháng hiện số tiền từng ngày,
nhập nhanh khoản chi, tự tạo loại chi tiêu, chạy cùng Windows và nhắc nhở khi tới giờ mà
hôm đó chưa nhập.

Tauri v2 (Rust) + React 19 + TypeScript + Vite + Tailwind CSS v4. Dữ liệu lưu bằng SQLite
ngay trong thư mục cài đặt app.

## Yêu cầu môi trường

- Rust (stable) + Visual Studio 2022 Build Tools (MSVC)
- Node.js 22+ và pnpm 10+

## Lệnh

```bash
pnpm install            # cài dependency frontend
pnpm tauri dev          # chạy app ở chế độ dev
pnpm build              # tsc + vite build (kiểm tra frontend)
cd src-tauri && cargo test   # test tầng Rust
pnpm tauri build        # build release + tạo installer
```

## Giấy phép

Copyright @ 2025 dtbao. All rights reserved.
