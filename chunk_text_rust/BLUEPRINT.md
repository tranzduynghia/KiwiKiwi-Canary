# Blueprint: lát chia văn bản

1. **Phạm vi:** chỉ port thuật toán thuần; Python và production không đổi.
2. **Hợp đồng:** đếm Unicode scalar theo code point, clamp giới hạn, tìm newline/space, đếm fence không chồng lấn, giữ nguyên các trường hợp góc cạnh của Python.
3. **Biên:** thư viện Rust độc lập, không dependency; ví dụ dòng hex chỉ dùng cho kiểm thử đối chiếu, không phải API production.
4. **An toàn:** cấm unsafe; không I/O hoặc trạng thái toàn cục trong thuật toán. Rust không biểu diễn surrogate đơn lẻ; limit là số nguyên i64 thay vì chuyển đổi động của Python.
5. **Xác minh:** test đơn vị, doctest và đối chiếu thực tế Python với fixture biên cùng mẫu xác định; so sánh chính xác từng đoạn, không dùng epsilon.
6. **Chuyển đổi và hiệu năng:** chưa kết nối production hay cam kết parity toàn miền. Không benchmark, SIMD hoặc PGO khi chưa có workload đại diện; rollback bằng cách không tích hợp thư viện.
