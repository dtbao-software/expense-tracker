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
pnpm tauri build        # build release + tạo installer NSIS
```

Cổng dev là **1430** (không phải 1420 mặc định của Tauri).

### Icon

`app-icon.svg` ở gốc repo là bản gốc duy nhất của icon. Sửa nó rồi sinh lại bộ icon:

```bash
pnpm tauri icon app-icon.svg
```

Lệnh này ghi đè `src-tauri/icons/`, đồng thời sinh thêm `android/`, `ios/` và `64x64.png`
mà app không dùng — xoá chúng đi trước khi commit.

### Script (khuyến nghị dùng thay lệnh tay)

```bash
python docs/scripts/build-release.py              # cargo test -> frontend -> installer NSIS
python docs/scripts/build-release.py --skip-tests --open

python docs/scripts/build-run-dev.py              # chạy dev
python docs/scripts/build-run-dev.py --reset-db   # xóa DB dev, chạy lại từ trống
python docs/scripts/build-run-dev.py --remind-now --autostart   # dựng lại đúng tình huống
                                                  # đăng nhập Windows mà chưa nhập gì
python docs/scripts/build-run-dev.py --cdp        # mở DevTools ở http://127.0.0.1:9222
```

`build-release.py` chặn build khi app còn đang chạy (nếu không sẽ chỉ nhận được lỗi
`LNK1104` khó hiểu) và in ra đường dẫn + kích thước file setup.
`build-run-dev.py` chặn sớm khi cổng dev đã bị chiếm, vì `strictPort` bật nên Vite
không tự nhảy cổng khác.

## Cài đặt

`pnpm tauri build` sinh file setup tại:

```
src-tauri/target/release/bundle/nsis/Quản lý chi tiêu_<version>_x64-setup.exe
```

Installer chạy ở chế độ `currentUser`: **không cần quyền admin**, mặc định cài vào
`%LOCALAPPDATA%\Quản lý chi tiêu` và có trang cho phép chọn thư mục khác.

## Dữ liệu

Toàn bộ dữ liệu nằm trong **một tệp SQLite `data.db` đặt cạnh file .exe**, tức là trong
thư mục bạn chọn khi cài. Sao lưu = copy tệp đó (hoặc cả thư mục). Đường dẫn thực tế hiện
trong *Cài đặt → Dữ liệu*, kèm nút mở thư mục.

Lưu ý: nếu chọn cài vào thư mục cần quyền admin (ví dụ `C:\Program Files`), ứng dụng sẽ
không ghi được dữ liệu và báo lỗi rõ ràng — hãy chọn thư mục khác.

## Nhắc nhở

Ứng dụng chạy ẩn trong khay hệ thống; bấm X chỉ ẩn cửa sổ, thoát hẳn bằng menu khay →
*Thoát*. Tới giờ đã đặt mà hôm đó chưa nhập khoản nào, ứng dụng gửi thông báo và mở màn
hình nhập. Nếu máy vừa đăng nhập mà đã quá giờ nhắc, cửa sổ mở ngay.

## Giấy phép

Copyright @ 2025 dtbao. All rights reserved.
