# Hướng dẫn agent: chuyển KiwiKiwi sang Rust

## Mục tiêu và giới hạn

Chuyển dần ứng dụng hiện tại sang Rust mà không làm đổi hành vi người dùng, giao thức/tích hợp, hoặc hợp đồng lưu trữ. Giữ tương thích với bot Discord (lệnh, sự kiện, quyền và vòng đời), gọi Gemini, dashboard HTTP/HTML/JS/CSS, API và mã trạng thái, OAuth2/cookie/CSRF, xác thực/Step-up/RBAC, MongoDB Atlas và schema/collection hiện hành, biến môi trường, `/health`, cấu hình động, quy trình chạy container và CLI `init_admin.py`. Bảo toàn cả chính sách bảo mật (đặc biệt không rò bí mật/hash; mã hóa tunnel token), giới hạn payload/rate, đồng bộ, thời gian, và hành vi lỗi. Đừng thay đổi giao diện/API/schema hay chính sách deploy để “đơn giản hóa” nếu chưa có kiểm thử tương thích và phê duyệt.

Chỉ thay mã cần cho port; không sửa tính năng ngoài phạm vi, không thay dependency/endpoint/format dữ liệu, và không xóa bản Python trước khi Rust thay thế đã qua kiểm thử tương đương cùng kế hoạch chuyển đổi được duyệt. Chưa có manifest hay workspace Rust trong repository tại thời điểm khảo sát; coi kiến trúc Rust, framework và runtime là quyết định cần xác nhận, không phải điều đã tồn tại.

## Hiện trạng và hướng tổ chức đích

Hiện trạng là ứng dụng Python: `bot.py` là entry point, `init_admin.py` là CLI; `app/main.py` là composition root khởi tạo dependency dùng chung cho bot và dashboard. `app/bot/`, `app/core/`, `app/features/{audit,auth,chat,config,legal,models,monitoring,permissions,sessions}/` chứa adapter, dịch vụ và logic theo miền; `app/web/` tích hợp web. `templates/`, `static/` là UI; `tests/` có pytest, gồm kiểm thử API, bảo mật, lifecycle và tính năng. `Dockerfile`, `docker-entrypoint.sh`, requirements và README mô tả chạy/deploy hiện tại.

Khi được duyệt, tổ chức Rust theo miền và biên tích hợp tương ứng, không bê nguyên từng file máy móc. Đề xuất workspace Cargo có crate ứng dụng chạy bot/web, thư viện miền dùng chung nếu hợp lý, và binary CLI admin; map `core` sang cấu hình, lỗi, bảo mật, persistence và runtime; mỗi `features/<miền>` thành module tách rõ model/domain, service/use-case, repository và adapter; bot/web là adapter ở rìa. Giữ `templates/`, `static/` cùng đường dẫn tài nguyên ổn định. Chốt crate/framework, async runtime, MongoDB driver, cách đóng gói workspace và chiến lược chạy song song trước khi scaffold; không tạo cấu trúc chỉ vì đề xuất này.

## Nguyên tắc port Rust

- Biểu diễn ID, quyền, trạng thái phiên, cấu hình và dữ liệu API bằng kiểu miền rõ ràng; phân biệt thiếu/null/giá trị mặc định và validate tại biên. Dùng kiểu serializable có kiểm soát để giữ nguyên BSON/JSON, field name, giá trị mặc định và backward compatibility.
- Trả lỗi có kiểu theo miền/tầng; chuyển lỗi ở biên có ngữ cảnh, không nuốt lỗi hay trả lỗi nội bộ/secret cho client. Duy trì mã HTTP và thông điệp/hành vi công khai đã được xác nhận.
- Ưu tiên ownership và borrow; clone chỉ khi cần tại biên. Dùng `Arc`/`Mutex`/`RwLock` hoặc primitive async phù hợp theo chia sẻ thực tế; khóa ngắn, tránh giữ guard qua await, xác định rõ hủy tác vụ và shutdown.
- Không giả định runtime bất đồng bộ hiện có tương đương Rust. Giữ tính đồng thời, thứ tự, timeout, retry, rate limit, cooldown và đồng bộ write-behind; kiểm thử race/lifecycle. Không đưa blocking DB, crypto, filesystem hay tiến trình hệ thống lên executor mà không xử lý phù hợp.
- Chỉ thêm dependency khi cần và được rà soát: mức duy trì, giấy phép, tính năng TLS/proxy, bảo mật, kích thước binary và tương thích nền tảng. Không dùng `unsafe` nếu không có lý do đặc biệt, review và tài liệu hóa; không thêm dependency thay thế crypto tùy tiện.
- Secrets lấy từ môi trường/kho bí mật; không log, serialize, commit hoặc đưa vào argv. Giữ TLS trực tiếp của MongoDB và chính sách proxy hiện hành. Không tuyên bố parity chỉ dựa trên biên dịch thành công.

## Quy trình chuyển đổi

1. Đầu mỗi nhiệm vụ đọc lại `AGENTS.md` và chỉ dẫn ở thư mục con, README, manifest/config liên quan; xác định yêu cầu và hợp đồng hiện hành. Ghi nhận trạng thái git để không đụng thay đổi sẵn có.
2. Lập bản đồ luồng và phụ thuộc của đúng miền cần port; đọc implementation cùng test liên quan. Chốt hành vi hiện tại bằng test/fixture hoặc golden request-response trước khi viết lại. Nếu hành vi hoặc quyết định kiến trúc chưa rõ, nêu câu hỏi/chặn phạm vi thay vì đoán.
3. Port từng lát dọc nhỏ, theo thứ tự phụ thuộc; giữ adapter/entry point Python hoạt động trong giai đoạn chuyển tiếp. Gắn Rust qua biên rõ ràng, không port đồng loạt hoặc viết lại UI không liên quan.
4. Với mỗi lát, thêm kiểm thử Rust và kiểm tra tương đương Python, chạy kiểm tra liên quan; sau đó kiểm tra tích hợp và bảo mật. Chỉ chuyển traffic/entry point sau khi parity đạt và có cách rollback. Xóa mã cũ chỉ trong thay đổi riêng, sau xác nhận không còn caller/deployment phụ thuộc.
5. Cập nhật tài liệu, Docker/deploy và hướng dẫn vận hành đồng thời với thay đổi có liên quan. Báo cáo file/phạm vi, lệnh đã chạy, kết quả, giới hạn và quyết định còn mở.

## Kiểm tra và lệnh

Đã xác minh từ README/manifest (đây là lệnh Python hiện tại, không phải lệnh Rust):

```sh
pip install -r requirements.txt
python bot.py
pip install -r requirements.txt -r requirements-dev.txt
pytest -v
```

README cũng ghi lệnh build CSS khi sửa Tailwind trong template/JS:

```sh
npx tailwindcss@3 -i static/css/tailwind.input.css -o static/css/tailwind.css --minify
```

Các lệnh trên được ghi trong tài liệu repository nhưng chưa được chạy/xác minh trong nhiệm vụ khảo sát này. Test hiện dùng `pytest` và `pytest-asyncio`; không thấy cấu hình pytest/ruff/black/mypy trong TOML được khảo sát. Không có lệnh Rust build/test/lint/format đã xác minh vì chưa có `Cargo.toml`/workspace. Sau khi thiết lập Rust, đề xuất bổ sung CI và xác minh các lệnh chuẩn `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-targets` và `cargo test --workspace --doc`; đánh dấu là chưa thiết lập cho tới khi manifest, toolchain, dependencies và CI thực sự hỗ trợ. Không thay các lệnh vận hành Python trước khi đường chạy Rust được thiết lập và kiểm chứng.

## Tiêu chí tương đương, an toàn và tài liệu

- Dùng test hồi quy theo module hiện có và kiểm thử tích hợp: Discord command/event; API method/path/status/body/header; login/OAuth/CSRF/session revoke/Step-up; authorization; Gemini request/response, cooldown; MongoDB collection/index/BSON và dữ liệu cũ; config reload; health, tunnel/proxy, shutdown; template và static asset. Dùng fixture/golden hoặc chạy hai implementation trên cùng input khi khả thi; so sánh cả lỗi và side effect, không chỉ output thành công.
- Kiểm thử migration dữ liệu hai chiều/đọc dữ liệu cũ, null/missing/field bổ sung, thời gian/timezone và session hiện hữu. Không đổi schema hay chuẩn hóa dữ liệu ngầm.
- Kiểm tra secret redaction, CSRF, SSRF/host trust, authz, input/payload limits, rate limit, HTML sanitization, TLS, mã hóa token và lỗi phụ thuộc; không ghi secret/hash/token vào log/test artifact. Rà soát dependency mới và lockfile.
- Cập nhật README, env example, hướng dẫn admin, Docker/entrypoint/deploy, endpoint/API và cách kiểm thử khi thay đổi thực sự ảnh hưởng chúng; giữ nội dung khớp trạng thái đã triển khai.

## Điểm cần xác nhận

Repository chưa xác định toolchain/phiên bản Rust, framework Discord/web, runtime async, MongoDB driver, ranh giới crate, chiến lược tích hợp Python–Rust hoặc thời điểm loại bỏ Python. Chưa có CI/lệnh Rust, tiêu chuẩn tương thích API có version hay bộ fixture parity độc lập được thấy trong phần đã khảo sát. Xác nhận các lựa chọn này với maintainer trước khi khóa kiến trúc hoặc thay đổi hợp đồng; coi các lệnh Rust nêu trên là đề xuất cần thiết lập.
