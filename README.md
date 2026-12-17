# Caro 20x20 — Rust + Bevy (0.20)

Game cờ Caro 20x20 viết bằng Rust + Bevy 0.20 theo kiến trúc module tách biệt hoàn toàn **logic lõi (`core`)** và **tầng hiển thị/ECS (`game`)**.

## Chạy game & test
```sh
cargo test   # Chạy unit test cho bàn cờ và AI Bot
cargo run    # Mở game (lần đầu compile Bevy sẽ mất ít phút)
```

## Tính năng
- **Menu chính**: chọn `2 Người chơi` hoặc `Đấu với Bot`; với Bot có thể chọn độ khó `Dễ / Trung bình / Khó` và phe `X (đi trước) / O (đi sau)`. Có màn hình Hướng dẫn và nút Thoát game.
- **Trong ván**:
  - HUD hiển thị cấu hình ván, lượt đi hiện tại (kèm trạng thái Bot đang nghĩ), số nước đi và tọa độ nước cuối.
  - Nút **Hoàn tác (U / Ctrl+Z)** tự động bật/tắt theo lịch sử nước đi và số lượt còn lại; mỗi người chơi có **3 lần Hoàn tác** ở chế độ 2 người, còn chế độ Bot người chơi có **3 lần** (Hoàn tác sẽ lùi cả nước của Bot để bạn đánh lại).
  - Nút **Chơi lại (R)** giữ nguyên cấu hình; **Menu (Esc)** quay về Menu chính.
  - Bàn cờ 20x20 có tọa độ cột `A–T`, hàng `1–20`; đánh dấu ô đang rê chuột (kèm quân mờ xem trước), ô nước đi cuối và đường thắng nổi bật khi kết thúc.
- **Luật chơi**: giữ nguyên luật thắng 5 quân liên tiếp theo hàng ngang, dọc hoặc chéo.
- **AI Bot**: 3 mức độ (tìm kiếm trước 1 / 2 / 4 nước), ưu tiên thắng/chặn ngay, sắp xếp nước đi và cắt tỉa Alpha-Beta; bàn cờ dùng bộ đếm lân cận để sinh ô ứng viên nhanh.

## Điều khiển
- **Chuột trái**: Đặt quân X/O vào ô trống.
- **`R`**: Chơi lại ván mới ở cấu hình hiện tại.
- **`U` / `Ctrl+Z`**: Hoàn tác nước đi (trong ván hoặc ngay sau khi ván kết thúc, tối đa 3 lần theo cấu hình).
- **`Esc`**: Quay về Menu chính (hoặc đóng hộp Hướng dẫn khi đang mở).

## Cấu trúc module
```text
src/
├── main.rs               # Khởi tạo cửa sổ và đăng ký các Bevy Plugin
├── core/                 # Logic thuần Rust (không phụ thuộc Bevy, dễ test & mở rộng)
│   ├── types.rs          # BOARD_SIZE (20), WIN_LENGTH (5), Player, GameMode, Difficulty, GameConfig, WinLine, coord_label
│   ├── board.rs          # Quản lý ô cờ, đặt/hoàn tác quân, kiểm tra thắng 4 hướng, lọc ô ứng viên bằng bộ đếm lân cận
│   └── bot.rs            # AI Bot theo độ khó (thắng/chặn ngay + Alpha-Beta + heuristic)
└── game/                 # Tầng Bevy ECS chia theo Plugin độc lập
    ├── mod.rs            # AppState (Menu / Playing / GameOver), ActiveGame, lịch sử nước đi, Messages, GameUpdateSet
    ├── board_view.rs     # Vẽ lưới 20x20, tọa độ A–T/1–20, quân X/O, hover/ghost, nước cuối, đường thắng
    ├── input.rs          # Chuyển tọa độ chuột -> ô cờ, phím tắt R / U / Ctrl+Z / Esc
    ├── bot_system.rs     # Điều phối lượt đánh của Bot theo độ khó với delay tự nhiên
    └── ui.rs             # Menu chọn chế độ/độ khó/phe, Hướng dẫn, HUD lượt chơi, màn hình kết thúc
```
