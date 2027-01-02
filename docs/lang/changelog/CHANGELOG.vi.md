# Nhật ký thay đổi (Tiếng Việt)

<p align="center">
  <a href="../../../CHANGELOG.md">English</a> · <a href="CHANGELOG.es.md">Español</a> · <a href="CHANGELOG.zh.md">简体中文</a> ·
  <a href="CHANGELOG.ru.md">Русский</a> · <a href="CHANGELOG.uk.md">Українська</a> · <a href="CHANGELOG.fa.md">فارسی</a> ·
  <a href="CHANGELOG.ar.md">العربية</a> · <a href="CHANGELOG.tr.md">Türkçe</a> · <b>Tiếng Việt</b>
</p>

> Bản dịch máy của nhật ký thay đổi tiếng Anh. Nếu có chỗ chưa rõ, bản tiếng Anh là bản chuẩn. Hoan nghênh góp ý sửa lỗi qua issue trên GitHub.

Mỗi bản phát hành giải thích điều gì đã thay đổi và vì sao nó quan trọng với bạn. Các bản đã cài tự cập nhật (Cài đặt → Tự động cài bản cập nhật Reality Hop). Để cập nhật thủ công, hãy tải `RealityHop.exe` (Windows) hoặc tệp `.dmg` cho máy Mac của bạn từ trang phát hành.

## 2.2.4 (2027-01-01)

**Vì sao nên cập nhật:** router lại nhận được sing-box 1.14.13 trở lên.

- Đã sửa: lõi router không build được với sing-box 1.14.13, vì bản này đổi một dòng mà bước build cần sửa. Router bị giữ ở 1.14.12.
- Đã nâng cấp: serde_json 1.0.158 và các crate khác trong Cargo.lock.

## 2.2.3 (2026-12-27)

**Vì sao nên cập nhật:** các thiết bị sau router không còn rò rỉ DNS, IPv6 hay lưu lượng khác ra ngoài đường hầm, cuộc gọi và trò chơi qua UDP hoạt động ở đó, và các nút rất chậm được thay.

- Bảo mật: DNS của các thiết bị mà router đưa qua đường hầm giờ cũng đi qua đường hầm, tới máy chủ tên trong Cài đặt. Trước đây nhà mạng của bạn có thể đọc được. Tên trong mạng của bạn (`.lan`) vẫn do router trả lời.
- Bảo mật: khi bạn chọn từng thiết bị, IPv6 của chúng bị từ chối để chúng dùng IPv4 trong đường hầm. Trước đây nó đi ra ngoài đường hầm.
- Bảo mật: khi sing-box trên router ngừng chạy, các thiết bị trong đường hầm mất internet thay vì đi ra ngoài đường hầm. Việc nạp lại tường lửa cũng không còn để lọt lưu lượng.
- Bảo mật: bản cập nhật sing-box cho đường hầm trên PC cần chứng thực bản dựng của GitHub từ chính workflow của sing-box. Nếu thiếu hoặc sai thì bị từ chối.
- Bảo mật: các tệp cấu hình trên router, vốn chứa khóa của nút, chỉ root đọc được.
- Đã sửa: sau khi một thiết bị trong đường hầm dùng một máy chủ UDP (cuộc gọi, trò chơi, WireGuard), router bỏ mọi gói UDP sau đó tới máy chủ ấy từ tất cả thiết bị.
- Đã sửa: phần kiểm tra tốc độ bỏ qua các nút chậm nhất (dưới khoảng 5 Mbps) nên chúng vẫn được dùng. Giờ chúng được thay.
- Thay đổi: sau bản cập nhật này hãy bấm Đẩy lên router một lần để router nhận các bản sửa.
- Đã nâng cấp: Rust 1.101.0, ureq 3.6.1, action-gh-release 3.1.1 và các crate khác trong Cargo.lock.

## 2.2.2 (2026-12-22)

**Vì sao nên cập nhật:** bản cập nhật chỉ được cài khi chữ ký của GitHub chứng minh kho mã này đã dựng ra nó, bạn có thể dùng nhiều router, và nhật ký thay đổi có đủ 9 ngôn ngữ.

- Mới: nhiều router. Mỗi router có khóa SSH, tên, danh sách thiết bị và cấu hình riêng. Reality Hop tìm router của mạng bạn đang dùng qua địa chỉ phần cứng và qua khóa nào mở được nó, rồi tự chuyển. Thêm router trong Cài đặt → Các router của bạn.
- Bảo mật: mỗi bản cập nhật và mỗi bản dựng cho router giờ cần chứng thực bản dựng của GitHub từ chính workflow của kho mã này, cho đúng phiên bản đó. Nếu thiếu hoặc sai thì bị từ chối. Các bản tới 2.2.1 cập nhật thêm một lần nữa bằng cách kiểm tra cũ.
- Bảo mật: tệp khóa router của riêng bạn phải là Ed25519, ECDSA, hoặc RSA ít nhất 3072 bit. Khóa do Reality Hop tạo vốn đã là Ed25519.
- Bảo mật: bước quản trị của trình cài đặt không còn đi theo liên kết tới thư mục khác, chỉ nạp các mô-đun PowerShell của chính Windows, và đọc người dùng cùng thư mục Windows từ chính Windows.
- Đã sửa: khi việc sao chép lỗi trong lúc cài đặt hoặc cập nhật (đĩa đầy, chống virus), chương trình hoặc sing-box có thể bị mất. Giờ bản cũ được đặt lại.
- Đã sửa: phần cài đặt không còn cài vào thư mục có tệp khác. Việc gỡ cài đặt sẽ xóa cả những tệp đó.
- Đã sửa: Thêm khóa vào router dùng lại khóa do Reality Hop tạo sau khi bạn đã dùng tệp khóa của riêng mình.
- Thay đổi: nhật ký thay đổi được dịch ra đủ 9 ngôn ngữ. Ghi chú phát hành bắt đầu bằng liên kết tới chúng.
- Thay đổi: danh sách nút và phản hồi API lớn hơn 64 MB bị từ chối.
- Đã nâng cấp: action-gh-release 3.1.0, fancy-regex 0.22.0, libc 0.2.192 và các crate khác trong Cargo.lock.

## 2.2.1 (2026-12-13)

**Vì sao nên cập nhật:** cửa sổ không còn hiện mọi nút là đã chết, hay đường hầm PC là đã tắt, khi PIA vừa kết nối lại.

- Đã sửa: quanh lúc PIA kết nối lại, kết nối tới API điều khiển của đường hầm PC có thể bị treo vài giây. Chỉ một phản hồi bị mất cũng khiến cả 6 nút bị đánh dấu "Đã chết · api tắt" cho tới lần kiểm tra sau. Giờ API được hỏi tối đa 3 lần, và các nút không kiểm tra được hiện là "chưa kiểm tra qua đường hầm", không phải đã chết.
- Đã sửa: sau khi khởi động lại đường hầm, cửa sổ có thể kiểm tra quá sớm và hiện "Tắt" cùng "Chờ khởi động lại PC". Giờ nó chờ tới khi PIA ổn định và đường hầm phản hồi.
- Thay đổi: sửa dấu câu và cách diễn đạt trong README, ở cả 9 ngôn ngữ.
- Đã nâng cấp: tauri 2.13.1, tauri-build 2.8.1, action-gh-release 3.0.6 và các crate khác trong Cargo.lock.

## 2.2.0 (2026-12-09)

**Vì sao nên cập nhật:** bạn có thể thêm máy chủ VLESS + REALITY của riêng mình, trình theo dõi vượt qua các lần PIA gián đoạn mà không vứt bỏ nút tốt, và việc quét nút xong nhanh hơn.

- Mới: Cài đặt có thẻ "Máy chủ của riêng bạn". Dán liên kết `vless://` hoặc điền các ô. Máy chủ của bạn được đưa vào đường hầm PC và router, luôn được dùng trước và không bao giờ bị thay. Tối đa 5, để còn một ô cho nút công cộng làm dự phòng. Chỉ chấp nhận VLESS + REALITY với luồng vision trên cổng 443 tại một địa chỉ IPv4 công cộng.
- Mới: nút bị lỗi trong nhật ký đường hầm PC ở 2 lần PIA rớt trong một ngày sẽ bị thay.
- Đã sửa: trong lúc gián đoạn, một vòng kiểm tra mà không nút nào đạt không còn bị tính lỗi cho các nút, nên kho nút không bị xóa sạch. Nút được kiểm tra riêng vẫn bị tính.
- Đã sửa: khi PIA vẫn mất kết nối, các lần kiểm tra cứu bắt đầu mỗi 5 phút rồi giãn dần tới mỗi 30 phút, thay vì mỗi 5 phút suốt nhiều giờ.
- Đã sửa: kiểm tra tốc độ chờ 5 phút sau khi trình theo dõi khởi động. Thời điểm kiểm tra tốc độ và làm mới kho nút gần nhất được giữ qua lần khởi động lại, nên việc khởi động lại không làm chúng chạy sớm.
- Đã sửa: các dòng nhật ký nêu tên danh sách không tải được, và ghi "không nút nào tải được gì" khi mọi nút đều đo được 0 Mbps. Dòng tốc độ trống đã bị bỏ.
- Thay đổi: quét nút chạy tối đa 64 kiểm tra bắt tay cùng lúc với giới hạn 8 giây, và 256 kiểm tra cổng cùng lúc, nên mỗi lần quét mất ít thời gian hơn.
- Đã nâng cấp: serde 1.0.230 (bản 1.0.229 đã bị thu hồi) và các crate khác trong Cargo.lock.

## 2.1.9 (2026-12-06)

**Vì sao nên cập nhật:** tắt trình theo dõi nền giờ thực sự ngăn nó khởi động khi đăng nhập, và bật nó không còn báo Task Scheduler từ chối.

- Đã sửa: tác vụ đăng nhập do một bước quản trị tạo ra không thể bị ghi đè, nên khi bật trình theo dõi, nó chuyển sang thư mục Startup và báo Task Scheduler từ chối. Tác vụ đã chạy trình theo dõi cho bạn giờ được coi là đã có sẵn.
- Đã sửa: tắt trình theo dõi vẫn để lại tác vụ đăng nhập đó, nên nó vẫn khởi động khi đăng nhập. Giờ tác vụ luôn bị xóa, với một lời nhắc UAC khi chỉ quản trị viên mới xóa được.
- Đã nâng cấp: serde_json 1.0.157, fancy-regex 0.21.0, ureq 3.6.0, cargo-deny 0.22.3 và các crate khác trong Cargo.lock.

## 2.1.8 (2026-12-01)

**Vì sao nên cập nhật:** cửa sổ không còn báo các nút đang hoạt động cần khởi động lại trong khi một bộ nút mới chờ PIA ngắt kết nối.

- Đã sửa: khi PIA đang kết nối, bộ nút mới chờ lần khởi động lại đường hầm PC kế tiếp để PIA không bị rớt. Lúc đó cửa sổ hiện các nút là đang chờ và yêu cầu khởi động lại, dù các nút đang chạy vẫn tốt. Giờ nó hiện và kiểm tra các nút mà đường hầm PC đang chạy, và cho biết bộ mới đang chờ.
- Đã nâng cấp: windows-sys 0.101.0 và các crate khác trong Cargo.lock.

## 2.1.7 (2026-11-30)

**Vì sao nên cập nhật:** sing-box trên máy tính này và trên router được kiểm tra ở mỗi lần kiểm tra cập nhật, lệnh gửi router an toàn hơn, và bản dựng phát hành không còn dùng crate đã bị thu hồi.

- Thay đổi: Kiểm tra cập nhật giờ cũng kiểm tra sing-box cho máy tính này và router, và hiện một dòng cho mỗi bên. sing-box mới hơn cho máy tính này được cài ngay; với router thì hỏi trước.
- Thay đổi: kiểm tra nền tìm sing-box mới mỗi 6 giờ, không phải mỗi ngày một lần. Khi cửa sổ đóng, bản dựng mới cho router được báo một lần.
- Thay đổi: Để sau trên đề nghị cập nhật router ẩn nó trong 4 giờ, không phải 3 ngày.
- Đã sửa: hai lần cập nhật sing-box có thể chạy cùng lúc và ghi đè lên nhau. Giờ mỗi lúc chỉ chạy một lần.
- Bảo mật: lệnh gửi router truyền khóa bí mật API, nhãn và địa chỉ nút dưới dạng giá trị trong dấu nháy. Chỉ một địa chỉ IPv4 công cộng thuần túy mới tới được shell của router.
- Bảo mật: sha2 0.11.2 đã bị thu hồi khỏi crates.io. Reality Hop giờ dùng 0.11.3.
- Thay đổi: thẻ tặng sao trên trang cài đặt giống thẻ trong cửa sổ cập nhật.
- Thay đổi: Tauri 2.13.0, action-gh-release 3.0.5 và các crate được cập nhật.

## 2.1.6 (2026-11-27)

**Vì sao nên cập nhật:** đề nghị cập nhật router không còn bị khuất sau Cài đặt, Cài đặt gọi đúng tên bản nâng cấp, và kiểm tra cập nhật không còn lỗi sau vài lần khởi động lại.

- Đã sửa: Cài đặt gọi một bản alpha hoặc beta mới hơn, chẳng hạn từ 1.15.0-alpha.13 lên 1.15.0-alpha.15, là hạ cấp.
- Đã sửa: đóng Cài đặt khi đề nghị cập nhật router đang chờ phía sau bị tính là Để sau và ẩn đề nghị trong 3 ngày. Giờ đề nghị hiện lại sau khi Cài đặt đóng.
- Đã sửa: vài lần khởi động lại trong một giờ dùng hết giới hạn yêu cầu của GitHub, và kiểm tra cập nhật lỗi với HTTP 403. Phản hồi của GitHub được giữ 15 phút, và phản hồi gần nhất được dùng khi GitHub từ chối.
- Thay đổi: quy trình dựng cho router tạo commit dưới tên chủ kho mã, không phải github-actions[bot].

## 2.1.5 (2026-11-27)

**Vì sao nên cập nhật:** Kiểm tra ngay và việc khởi động lại đường hầm không còn hiện các nút đang hoạt động là đã chết trong lúc PIA kết nối lại.

- Đã sửa: Kiểm tra ngay và lần kiểm tra sau khi khởi động lại đường hầm kiểm tra nút trong lúc PIA đang kết nối lại và hiện các nút hoạt động là đã chết. Giờ chúng chờ PIA, tối đa 45 giây, và kiểm tra lại nút bị lỗi sau 10 giây trước khi đánh dấu là đã chết.
- Thay đổi: các bản dựng sing-box cho router được kiểm tra mỗi 6 giờ và tự phát hành sau các bài kiểm tra trên Linux, không cần gộp pull request. Reality Hop vẫn hỏi trước khi cập nhật router.

## 2.1.4 (2026-11-27)

**Vì sao nên cập nhật:** đường hầm PC không còn giữ nút chết khi PIA đang kết nối, thiết bị của router không còn nhận các nút chỉ lỗi từ router, và router khởi động lại đường hầm sau khi bị sập.

- Đã sửa: khi PIA đang kết nối, đường hầm PC giữ bộ nút cũ cho tới khi PIA hiện "Disconnected", điều hiếm khi xảy ra. Giờ nó nhận bộ đang chờ khi PIA rớt, hoặc khi chưa tới một nửa số nút đang chạy còn hoạt động.
- Đã sửa: các nút chỉ lỗi từ router không bao giờ được thay. Lần kiểm tra mỗi giờ giờ cũng kiểm tra đường hầm của router và thay các nút lỗi ở đó hai lần, cách nhau 30 giây.
- Đã sửa: nếu sing-box trên router bị sập hoặc không chạy lại sau khi khởi động lại, thiết bị của router mất internet. Tính năng tự sửa của router giờ khởi động lại nó trong vòng 2 phút. Dịch vụ được tắt có chủ ý thì được để yên.
- Thay đổi: Rust 1.100.1, cargo-deny 0.22.2 và các crate được cập nhật.

## 2.1.3 (2026-11-25)

**Vì sao nên cập nhật:** có nhiều nút hơn để chọn, kiểm tra tốc độ không còn đánh trượt nút tốt, và Ứng viên hiện từng bài kiểm tra khi nó đang chạy.

- Đã sửa: bài kiểm tra tốc độ và kết nối lâu dài đánh trượt nút tốt khi CacheFly gửi một trang thay thế. Khi đó chúng chuyển sang Cloudflare.
- Đã sửa: một nút được giữ lại nhưng không đạt kiểm tra sau khi đổi có thể bị đánh dấu là hoạt động. Giờ nó được thay hoặc đánh dấu lỗi.
- Đã sửa: lỗi kiểm tra nút trong lúc PIA rớt bị tính cho nút. Giờ không còn bị tính.
- Đã sửa: các nút bấm Sửa bỏ nút đang chọn khi không có nút dự phòng nào cho kết quả tốt hơn. Giờ chúng giữ nó lại.
- Thay đổi: danh sách nút cũng lấy từ [morpheusadam/v2ray-config](https://github.com/morpheusadam/v2ray-config), được đọc trước, bên cạnh FastNodes. Ứng dụng, tài liệu và LICENSE đều nêu tên nguồn này.
- Thay đổi: các nút chậm, kể cả 0 Mbps, có bài kiểm tra tốc độ riêng.
- Thay đổi: Ứng viên hiện từng bài kiểm tra khi nó đang chạy và sắp xếp các hàng khi ping và kết quả về tới. Có nút bấm Kiểm tra tất cả. Một hàng để trống ping 443 trong lúc đang ping và không hiện "?" trong lúc tìm lý do lỗi. Nhật ký đếm các lý do lỗi.
- Thay đổi: thanh bận đầy dần từ trái sang phải theo thời gian thao tác đó mất ở lần trước, và cũng hiện ở trên cùng mỗi hộp thoại đang mở.

## 2.1.2 (2026-11-25)

**Vì sao nên cập nhật:** danh sách nút tải được trở lại, đường hầm trên Mac trụ vững khi PIA thay đổi, và việc quét tìm được các nút thực sự hoạt động nhanh hơn.

- Đã sửa: danh sách nút trả về 404 vì nguồn đã chuyển nó sang nhánh mới. Reality Hop đọc địa chỉ mới.
- Đã sửa: trên macOS, đường hầm PC đóng mọi kết nối mỗi khi PIA thay đổi tuyến.
- Đã sửa: trên máy Mac đứng sau PIA, ping 443 phản hồi trong khoảng 1 ms và không có ý nghĩa gì. Giờ nó đo thời gian máy chủ trả lời TLS hello.
- Đã sửa: một lần quét khi mạng gặp sự cố khiến nút tốt bị loại khỏi các lần kiểm tra sau. Các lỗi có thể qua đi sẽ hết hạn sau 1 giờ. Nút có chứng chỉ sai vẫn bị loại.
- Đã sửa: một loạt lần PIA rớt khởi động việc tìm nguyên nhân và kiểm tra nút cho từng lần rớt. Giờ mỗi loạt chỉ chạy một lần cho mỗi việc, và không đổi nút hay kiểm tra tốc độ cho tới khi PIA ổn định.
- Đã sửa: nút đã ghim bị bỏ khi PIA kết nối lại.
- Đã sửa: các địa chỉ kiểm tra còn sót của Reality Hop vẫn nằm trong danh sách bỏ qua của PIA.
- Đã sửa: cửa sổ có góc thanh cuộn màu trắng.
- Thay đổi: số nút hoạt động được tính trên đủ 6 ô ("5 / 6", không phải "5 / 5"). Ô trống hiện màu đỏ trong vòng của biểu tượng khay.
- Thay đổi: các nút được kiểm tra lại mỗi phút, với bài kiểm tra kết nối lâu dài và bài kiểm tra tốc độ tối thiểu. Việc điều hướng theo đúng máy chủ PIA đang dùng. Nhật ký có một dòng cho mỗi kết nối.
- Thay đổi: kiểm tra nút nhanh hơn, nút nhanh nhất được kiểm tra trước, và kiểm tra tốc độ công bằng hơn. Việc quét đi tiếp sau lô đầu và bổ sung cho đủ 6 nút.
- Thay đổi: kéo PC hoặc Router vào một nút để ghim nó. Cửa sổ hiện nút đã ghim là nút đang dùng. Ứng viên có Kiểm tra thêm 50 và nhãn 200ms+.
- Thay đổi: ở Pháp, Reality Hop tra tên bằng Cloudflare (1.1.1.2), vì Quad9 ngừng phục vụ Pháp.
- Thay đổi: biểu tượng thanh bên trên Mac giống Windows. Tài liệu có thêm ảnh chụp cài đặt trên Mac và cài đặt DNS của PIA.

## 2.1.1 (2026-11-24)

**Vì sao nên cập nhật:** PIA trở lại nhanh hơn sau khi rớt, nút chậm bị phát hiện trong vòng một giờ, và cửa sổ hiện nhiều thông tin hơn, khớp với khay.

- Đã sửa: sau khi PIA rớt, đường hầm giữ nguyên nút tới 10 phút dù nút đó đã ngừng chuyển lưu lượng. Giờ mọi nút được kiểm tra ngay khi rớt, và nút làm hỏng PIA nhưng vẫn qua được kiểm tra nhanh sẽ bị để sang một bên 10 phút.
- Đã sửa: nút chậm đi sau khi được chọn chỉ bị phát hiện bởi kiểm tra tốc độ mỗi 6 giờ. Giờ kiểm tra tốc độ chạy cùng mỗi lần kiểm tra định kỳ (Cài đặt: mỗi 1 đến 24 giờ), và vẫn chờ khi bạn chơi game hoặc tải xuống.
- Đã sửa: khay hiện nút chậm màu cam trong khi cửa sổ hiện màu xanh lá. Giờ cửa sổ đánh dấu nó "Hoạt động, nhưng chậm", và biểu tượng cửa sổ cùng chấm ở thanh bên theo khay.
- Đã sửa: tên công ty lưu trữ bị cắt ở 22 ký tự. Giờ giữ tối đa 60 và các tên bị cắt được tra lại.
- Đã sửa: các tệp ghi dở (.tmp) và tệp sót lại khác nằm lại trong thư mục cài đặt. Chúng được xóa khi khởi động, và rh-test.exe được xóa sau mỗi lần kiểm tra nút.
- Đã sửa: chú thích ở khay có thể mất phần cuối khi vượt quá 127 ký tự mà Windows hiện.
- Thay đổi: bảng nút và Ứng viên hiện công ty lưu trữ (NHÀ CUNG CẤP) và chỉnh độ rộng cột theo nội dung, chừa chỗ cho TRẠNG THÁI.
- Thay đổi: biểu đồ 24 giờ qua có nút bấm Xóa, mục chú giải PIA trở lại, tổng thời gian PIA ngừng và chú thích cho từng sự kiện. Báo cáo sự cố có thêm thời gian PIA ngừng.
- Thay đổi: chú thích ở khay hiện phiên bản.

## 2.1.0 (2026-11-23)

**Vì sao nên cập nhật:** PIA rớt ít hơn nhiều, nhất là khi hai máy tính dùng chung một router, và không kiểm tra tốc độ khi bạn chơi game.

- Đã sửa: khi máy tính khác đổi nút của router, máy này khởi động lại đường hầm ngay và PIA bị rớt. Giờ nó giữ các nút đang hoạt động khi PIA còn kết nối và nhận bộ mới khi PIA không kết nối hoặc ở lần khởi động lại sau.
- Đã sửa: một nút làm đứt kết nối dài vẫn qua mọi bài kiểm tra và làm PIA rớt vài phút một lần. Nút đang dùng trong 3 lần PIA rớt trong vòng một giờ giờ bị thay ngay và bị loại trong 12 giờ.
- Đã sửa: Bắt đầu sau khi Dừng, hoặc bật lại trình theo dõi nền trong Cài đặt, không khởi động lại trình theo dõi cho tới khi mở lại Reality Hop.
- Đã sửa: luồng trạng thái của PIA vẫn chạy sau khi trình theo dõi dừng.
- Đã sửa: cửa sổ và trình theo dõi có thể đổi nút và đường hầm cùng lúc, và nút Hủy của cửa sổ có thể dừng công việc của trình theo dõi. Giờ chúng lần lượt làm việc, và Hủy chỉ dừng thao tác của cửa sổ.
- Thay đổi: kiểm tra tốc độ mỗi 6 giờ chờ khi có lưu lượng qua đường hầm (chơi game, gọi, tải xuống), tối đa một ngày. Đổi một nút chậm nhưng vẫn hoạt động không còn khởi động lại đường hầm khi PIA đang kết nối.
- Thay đổi: các nút lấy từ router không còn bị kiểm tra tải xuống ngay tại chỗ.
- Thay đổi: báo cáo sự cố ẩn danh có thêm trạng thái đường hầm PC và PIA, ping của từng nút trong 48 giờ, và lịch sử hoạt động 48 giờ. Mọi thông tin cá nhân vẫn được bỏ đi.
- Thay đổi: rh-test.exe là liên kết cứng tới rh-core.exe thay vì bản sao thứ hai 79 MB, và việc chờ một chương trình dùng ít CPU hơn trên Windows.

## 2.0.7 (2026-11-21)

**Vì sao nên cập nhật:** Kiểm tra cập nhật trong Cài đặt giờ hiện cửa sổ cập nhật khi có bản cập nhật.

- Đã sửa: Kiểm tra cập nhật trong Cài đặt tìm thấy bản cập nhật nhưng không hiện. Giờ Cài đặt đóng lại và cửa sổ cập nhật mở ra.

## 2.0.6 (2026-11-21)

**Vì sao nên cập nhật:** chú giải 24 giờ qua không còn hiện mỗi nhãn hai lần.

- Đã sửa: chú giải 24 giờ qua có thể hiện PIA rớt, Đã thay nút, Khởi động lại đường hầm và Cứu hai lần khi biểu đồ được vẽ hai lần liên tiếp lúc cửa sổ mở.
- Thay đổi: jiff 1.0.2.

## 2.0.5 (2026-11-20)

**Vì sao nên cập nhật:** Dừng và Khởi động lại giờ thực sự đóng đường hầm PC, và các nút bấm thư mục cùng GitHub hoạt động trở lại.

- Đã sửa: Dừng để đường hầm PC tiếp tục chạy khi Windows không cho Reality Hop đóng nó, nên ứng dụng VPN vẫn kết nối được. Giờ Dừng đóng nó trong cùng bước UAC.
- Đã sửa: Khởi động lại bị lỗi "an old rh-core would not stop" và đường hầm giữ các nút cũ. Giờ Reality Hop yêu cầu UAC một lần để đóng nó, rồi khởi động với các nút mới.
- Đã sửa: Mở thư mục backend, Mở thư mục nhật ký, Tặng sao trên GitHub và Mọi thay đổi trên GitHub không làm gì trên Windows.
- Mới: bấm vào ô đường hầm PC khi nó ghi Cần khởi động lại để khởi động lại đường hầm.
- Mới: bấm vào một sự cố trên dòng trạng thái để tới nhật ký hoạt động; logs/core.log trong đó mở tệp ấy.
- Mới: cửa sổ cập nhật lần nào cũng xin tặng sao trên GitHub.
- Thay đổi: toml 1.2.2, toml_edit 0.25.20 và toml_parser 1.1.6.
- Thay đổi: mọi dòng trong nhật ký hoạt động, nhật ký cài đặt, dòng trạng thái và thông báo đều bắt đầu bằng chữ hoa. Ctrl+A chỉ chọn nhật ký, và thanh tiến trình ở yên trên cùng khi bạn cuộn.

## 2.0.4 (2026-11-20)

**Vì sao nên cập nhật:** nhãn và dòng trạng thái trong cửa sổ bắt đầu bằng chữ hoa, ở mọi ngôn ngữ.

- Thay đổi: dòng trạng thái, trạng thái hộp thoại, các bước cài đặt và chú thích khay giờ bắt đầu bằng chữ hoa (ví dụ "Đang kiểm tra", "Không qua đường hầm", "Lần tự kiểm tra tiếp theo"), ở cả 9 ngôn ngữ.
- Tài liệu: README liệt kê các mạng mà Reality Hop hoạt động bằng chữ hoa đầu, ở bản tiếng Anh và các bản dịch.
- Thay đổi: url 2.5.9, form_urlencoded 1.2.3, walkdir 2.5.1, và zbus 6.5.0 trên bản dựng Linux.

## 2.0.3 (2026-11-20)

**Vì sao nên cập nhật:** cửa sổ mở ở kích thước hiện đủ mọi thứ, và bản cập nhật do bạn tự chạy không còn hiện ghi chú hai lần.

- Đã sửa: cửa sổ mở hơi thấp, có thanh cuộn. Giờ nó lớn lên cho vừa ngay lần vẽ đầu, trong phạm vi màn hình.
- Đã sửa: sau khi bạn cài bản cập nhật bằng nút bấm Cập nhật, Reality Hop quay về trang chính. Phần có gì mới chỉ hiện sau khi cập nhật tự động.
- Đã sửa: trên Mac, mỗi lần cập nhật để lại thêm một Reality Hop trong mục ứng dụng gần đây của Dock. Giờ các bản cập nhật giữ nguyên thư mục ứng dụng.
- Tài liệu: hướng dẫn từng bước cho lần chạy đầu trên Mac (Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Vẫn mở), trong README, hướng dẫn khắc phục sự cố và ghi chú phát hành.
- Thay đổi: cc 1.11.3, và zcheapstr 1.4.0 cùng zruntime 0.2.4 trên bản dựng Linux.

## 2.0.2 (2026-11-19)

**Vì sao nên cập nhật:** sau khi cập nhật, Reality Hop giờ báo cho bạn và cho thấy điều gì đã thay đổi, và biểu tượng khay lại khớp với cửa sổ.

- Mới: lần đầu bạn mở Reality Hop sau khi cập nhật, nó cho thấy điều gì đã thay đổi kể từ phiên bản bạn từng dùng.
- Mới: sau khi tự động cập nhật ở chế độ nền, một thông báo cho biết phiên bản nào đang được cài.
- Mới: trang chào mừng của phần cài đặt và cửa sổ Có gì mới xin tặng sao trên GitHub, kèm liên kết.
- Đã sửa: biểu tượng khay quay về kết quả cũ hơn sau khi cửa sổ kiểm tra các nút, nên hai bên không khớp.
- Thay đổi: tệp tải cho Windows nhỏ hơn khoảng 220 KB. Reality Hop không còn dựng kèm các tính năng Tauri mà nó không bao giờ dùng.
- Tài liệu: ảnh chụp màn hình mới ở cả 9 ngôn ngữ.
- Thay đổi: serde_with 3.25.0, và zbus 6.4.0 cùng zcheapstr 1.3.0 trên bản dựng Linux.

## 2.0.1 (2026-11-19)

**Vì sao nên cập nhật:** Reality Hop chạy ít lệnh nền hơn trên Windows, nên trình quét bảo mật có ít lý do để gắn cờ nó hơn.

- Thay đổi: trên Windows, Reality Hop tìm và dừng các bản cũ, trình theo dõi và trình giám sát PIA qua chính Windows, không qua PowerShell và WMI.
- Thay đổi: trên Windows, máy tính không có tác vụ khởi động không còn hỏi Task Scheduler về nó mỗi lần khởi động. Câu trả lời được giữ trong `this-pc.json`.
- Đã sửa: cửa sổ chính hiện "PC + Router" với chữ R hoa.
- Tài liệu: huy hiệu README có góc bo tròn ở cả 9 ngôn ngữ.
- Thay đổi: pin-project-lite 0.2.18, và bản dựng kiểm tra các phụ thuộc bằng cargo-deny 0.22.0.

## 2.0.0 (2026-11-19)

**Vì sao nên cập nhật:** Reality Hop được viết lại bằng Rust: tệp tải nhỏ hơn nhiều, với cùng các nút, cài đặt và thiết lập router.

- Thay đổi: toàn bộ ứng dụng được viết lại bằng Rust với [Tauri](https://github.com/tauri-apps/tauri). Tệp tải cho Windows là 12 MB thay vì 43 MB, và mỗi ảnh đĩa cho Mac là 4.2 đến 4.6 MB thay vì 15 đến 16 MB.
- Thay đổi: trên Windows, bản cài chỉ là một tệp `RealityHop.exe`, không có thư mục `app-<version>` cần giải nén. Bản cập nhật thay tệp exe tại chỗ.
- Thay đổi: cửa sổ và trình theo dõi nền chạy trong một tiến trình. Mở Reality Hop khi trình theo dõi đang chạy sẽ mở cửa sổ của nó.
- Thay đổi: giao diện mới với góc bo tròn và các bảng nổi trong cửa sổ, hộp thoại và trình hướng dẫn cài đặt.
- Giữ nguyên: cập nhật từ 1.x giữ nguyên cài đặt, nút, kho nút, lịch sử, nhật ký, thiết lập router, khởi động khi đăng nhập và khởi động cùng máy của bạn. Không cần thiết lập lại gì.
- Mới: trên Mac, chạy Reality Hop từ ảnh đĩa giờ sẽ nhắc bạn kéo nó vào Ứng dụng trước. Mục đăng nhập trỏ tới ảnh đĩa sẽ ngừng hoạt động sau khi khởi động lại.
- Mới: trên Mac, nếu Reality Hop đã được chuyển sang thư mục khác, mục đăng nhập của nó sẽ trỏ tới chỗ mới ở lần khởi động kế tiếp.
- Lưu ý: trên Windows, cửa sổ dùng Microsoft Edge WebView2. Nó là một phần của Windows 11 và Windows 10 hiện hành.
- Tài liệu: ảnh chụp màn hình mới ở cả 9 ngôn ngữ, và hướng dẫn dựng cho mã nguồn Rust. Mã nguồn Python, các tệp dựng của nó và công cụ dựng bằng Python đã được gỡ khỏi kho mã; việc kiểm tra bản phát hành và dựng sing-box cho router giờ chạy bằng Rust (`rust/tools`). Bản 1.7.2 và cũ hơn vẫn còn trong các bản phát hành và lịch sử git.

## 1.7.2 (2026-11-17)

**Vì sao nên cập nhật:** Split Tunnel của PIA tự thiết lập trên Windows, Pháp có lựa chọn DNS dùng được, và bản cập nhật đến sớm hơn.

- Mới: trên Windows, Reality Hop tự thêm rh-core.exe và rh-test.exe vào Split Tunnel của PIA dưới dạng Bypass VPN. Các quy tắc của riêng bạn vẫn còn, và khi gỡ cài đặt chỉ quy tắc của nó bị xóa. Các bước thủ công và ảnh chụp vẫn có trong tài liệu cho ứng dụng VPN khác và phòng khi việc này lỗi.
- Mới: lần cài đặt đầu hỏi, sau phần ngôn ngữ, bạn có sống ở Pháp không. Quad9 ngừng phục vụ Pháp vào ngày 24 tháng 11 năm 2026 theo lệnh của tòa án Paris; "Có" chuyển cấu hình PC và router sang Cloudflare (1.1.1.1).
- Mới: Hiện ứng viên tiếp tục kiểm tra các nút kế tiếp có phản hồi trên 443 cho tới khi 6 nút hoạt động hoặc không còn nút nào.
- Thay đổi: kiểm tra cập nhật ứng dụng chạy 2 phút sau khi đăng nhập, rồi mỗi 6 giờ (trước đây là 15 phút, rồi hằng ngày). Mỗi lần kiểm tra là 1 lệnh gọi API GitHub; giới hạn là 60 mỗi giờ cho mỗi IP.
- Thay đổi: ứng dụng Mac bỏ các thư viện ảnh không bao giờ dùng, và ảnh đĩa dùng cách nén mạnh hơn (LZMA): tệp tải nhỏ hơn.
- Thay đổi: bản dựng phát hành kiểm tra từng chip Mac ngay khi bản dựng của chip đó xong, nên bản phát hành hoàn tất sớm hơn.
- Đã sửa: trên Mac, sau khi cập nhật, bản mới xóa bản cũ ngay thay vì 10 phút sau, trong khi bản cũ có thể vẫn đang thoát.
- Tài liệu: hãy lấy PIA cho Mac từ trang web của họ, không phải Mac App Store: bản trên App Store không có Multi-Hop hay Split Tunnel.

## 1.7.1 (2026-11-17)

**Vì sao nên cập nhật:** các bước cài đặt ở mọi ngôn ngữ giờ bao gồm cả Mac.

- Đã sửa: các README đã dịch chỉ nêu tệp tải cho Windows. Giờ mỗi bản liệt kê các tệp `.dmg` cho Apple silicon và Intel cùng macOS 15 trở lên.
- Đã sửa: hướng dẫn dựng giờ cho biết mỗi bản phát hành có tệp exe và cả hai ảnh đĩa Mac, mỗi tệp kèm một SHA-256.

## 1.7.0 (2026-11-17)

**Vì sao nên cập nhật:** Reality Hop giờ chạy trên Mac, cả Apple silicon và Intel, với kill switch của PIA đang bật.

- Mới: ứng dụng macOS (macOS 15 trở lên). Mỗi bản phát hành có `RealityHop-mac-apple-silicon.dmg` và `RealityHop-mac-intel.dmg`: kéo Reality Hop vào Ứng dụng. Nó giữ dữ liệu trong Thư viện của người dùng của bạn, khởi động khi đăng nhập mà không cần mật khẩu quản trị, hiện trình theo dõi trên thanh menu và tự cập nhật từ bản phát hành.
- Mới: trên Mac, Reality Hop tự thêm mình vào danh sách Split Tunnel của PIA (Bypass VPN) và giữ địa chỉ của 6 nút ở đó, nên kill switch và Advanced Kill Switch của PIA vẫn bật. Nút mới được thêm trước khi đường hầm chuyển sang chúng, nút cũ bị xóa sau đó; quy tắc của riêng bạn vẫn còn.
- Mới: Kiểm tra PIA trên Mac cảnh báo khi một ứng dụng DNS khác (như NextDNS) đang bật, vì nó khiến không tên nào phân giải được khi PIA đang kết nối.
- Đã sửa: khi Reality Hop đang dừng, việc đổi nút hoặc khởi động lại không còn khởi động đường hầm; các nút mới được dùng ở lần Bắt đầu kế tiếp.
- Đã sửa: sau khi một lần tra tên không có phản hồi, việc tải xuống đi qua đường hầm trước trong 10 phút thay vì chờ 30 giây mỗi lần.
- Đã sửa: vị trí của các nút được chọn khi cài đặt được điền ở lần kiểm tra đầu thay vì cứ là "?".
- Thay đổi: trên Mac, cửa sổ ghi "Mac" ở chỗ Windows ghi "PC", ở cả 9 ngôn ngữ.

## 1.6.2 (2026-11-16)

**Vì sao nên cập nhật:** trong tiếng Ba Tư và tiếng Ả Rập, các phiên bản sing-box như 1.15.0-alpha.13 giờ hiện đúng.

- Đã sửa: trong tiếng Ba Tư và tiếng Ả Rập, phiên bản có hậu tố (1.15.0-alpha.13) bị đảo các phần ở thanh bên, Cài đặt, cửa sổ cập nhật router và dòng trạng thái. Giờ chúng được đánh dấu là đọc từ trái sang phải.
- Tài liệu: ảnh chụp màn hình mới ở cả 9 ngôn ngữ, với bố cục thư viện ảnh mới.

## 1.6.1 (2026-11-16)

**Vì sao nên cập nhật:** cửa sổ giờ cho biết khi không liên lạc được router, thay vì hiện kết quả cũ của router như thể là mới.

- Đã sửa: khi ở ngoài mạng của router, các phần về router trong cửa sổ không hiện gì hoặc hiện dữ liệu cũ. Giờ ô đường hầm router hiện "Chưa kết nối", thẻ thiết bị của router hiện "Router chưa kết nối", và thanh bên hiện điều đó dưới phiên bản sing-box của router. Cả ba biến mất ở lần kiểm tra kế tiếp khi router phản hồi trở lại.

## 1.6.0 (2026-11-15)

**Vì sao nên cập nhật:** router giờ có thể chạy sing-box hiện hành, được dựng đủ nhỏ cho bộ nhớ flash của nó, thay vì bản 1.9.7 của GL.iNet.

- Mới: bản dựng sing-box riêng của Reality Hop cho router (router arm64). Cùng mã nguồn chính thức, bỏ mọi thứ router không dùng: 18 MB thay vì 27 MB. Có bản ổn định (1.14.4) và bản thử nghiệm (1.15.0-alpha.13).
- Mới: Reality Hop kiểm tra bản dựng mới cho router mỗi ngày một lần và hỏi trước khi cập nhật router. Việc cập nhật kiểm tra SHA-256, thử bản mới với cấu hình của router, giữ bản cũ trong RAM của router và đặt lại nếu bản mới không khởi động.
- Mới: Cài đặt cho chọn kênh của router: Giống máy tính này, Ổn định hoặc Bản thử nghiệm. Thanh bên hiện phiên bản sing-box trên PC và trên router.
- Thay đổi: Đẩy lên router gửi cấu hình theo định dạng mà sing-box của router đọc được (định dạng 1.12+ cho bản dựng mới, định dạng cũ cho gói của GL.iNet). DNS vẫn là Quad9 qua HTTPS bên trong đường hầm.
- Lưu ý: trang Plug-ins của router vẫn hiện gói 1.9.7 của GL.iNet. Thanh bên hiện phiên bản thực sự đang chạy. Xem router-core/README.md.

## 1.5.8 (2026-11-14)

**Vì sao nên cập nhật:** "Router đang dùng" giờ hiện ngay sau khi đổi nút, và có thể bấm Kiểm tra cập nhật nhiều lần.

- Đã sửa: sau Thay tất cả, một lần sửa, Đẩy lên router hoặc Cứu, các bảng không hiện nút của router cho tới lần Kiểm tra ngay kế tiếp. Giờ ứng dụng hỏi router ngay sau khi đẩy, và thêm một lần nữa sau 20 giây phòng khi router đổi nút.
- Thay đổi: Kiểm tra cập nhật luôn bấm được và hỏi GitHub ở mỗi lần bấm. Câu trả lời hiện bên dưới các nút bấm, kèm thời gian, thay vì trong một hộp bạn phải đóng.

## 1.5.7 (2026-11-14)

**Vì sao nên cập nhật:** các bảng nút giờ hiện đúng khi PC và router dùng cùng một nút.

- Đã sửa: khi PC và router dùng cùng máy chủ, chỉ hiện "PC đang dùng". Giờ cả hai bảng hiện "PC và Router đang dùng".
- Đã sửa: các bảng khớp nút đang dùng theo tên ô, nên một ô cùng tên nhưng khác máy chủ có thể bị đánh dấu. Giờ chúng khớp theo địa chỉ máy chủ.
- Thay đổi: Kiểm tra ngay cũng hỏi router đang dùng nút nào, bằng một yêu cầu nhanh. Việc này chỉ chạy khi liên lạc được router và không kiểm tra nút nào.

## 1.5.6 (2026-11-14)

**Vì sao nên cập nhật:** nhật ký hoạt động và báo cáo sự cố giữ hoàn toàn bằng tiếng Anh, để bộ phận hỗ trợ đọc được ở mọi ngôn ngữ.

- Đã sửa: trong tiếng Ba Tư, tiếng Ả Rập và các bản dịch khác, việc kiểm tra nút ghi "PC tunnel" và "Router devices" vào nhật ký hoạt động bằng ngôn ngữ đã chọn. Giờ nó ghi bằng tiếng Anh, như phần còn lại của nhật ký.

## 1.5.5 (2026-11-14)

**Vì sao nên cập nhật:** các bảng nút giờ cho thấy mỗi nút ngụy trang lưu lượng của bạn thành trang web nào.

- Mới: cột TRANG NGỤY TRANG trong các bảng nút ở thẻ chính nêu tên trang mà nút giả làm, ví dụ Cloudflare, Yahoo, Apple hoặc Microsoft. Cửa sổ chi tiết nút vẫn hiện địa chỉ đầy đủ.

## 1.5.4 (2026-11-13)

**Vì sao nên cập nhật:** ở một số kích thước cửa sổ, mở Cài đặt làm cửa sổ bị treo và dùng nửa nhân CPU. Điều đó không còn xảy ra.

- Đã sửa: các ô tổng quan có thể thay đổi kích thước lẫn nhau trong vòng lặp vô tận khi một dòng gợi ý nằm đúng ranh giới xuống dòng (ví dụ cửa sổ rộng 1300 px, cao 1000 px trở xuống). Khi đó cửa sổ bị treo lúc mở Cài đặt.

## 1.5.3 (2026-11-13)

**Vì sao nên cập nhật:** Reality Hop giờ nói 9 ngôn ngữ, kiểm tra 50 ứng viên thay vì 40, và việc kiểm tra nút không còn lỗi hay treo vì cổng bận, máy chậm hay tải xuống bị đứng.

- Mới: 9 ngôn ngữ: tiếng Anh, Tây Ban Nha, Trung giản thể, Nga, Ukraina, Ba Tư, Ả Rập, Thổ Nhĩ Kỳ và Việt. Chọn một ngôn ngữ ở lần khởi động đầu; đổi trong Cài đặt → Ngôn ngữ. Tiếng Ba Tư và Ả Rập đọc từ phải sang trái. Nhật ký hoạt động và báo cáo sự cố vẫn bằng tiếng Anh.
- Mới: các hướng dẫn đã dịch trong docs/lang, có liên kết ở đầu README.
- Thay đổi: mỗi lần quét kiểm tra 50 ứng viên nhanh nhất thay vì 40. Cài đặt đã lưu là 40 (mặc định cũ) được chuyển thành 50 một lần.
- Thay đổi: kiểm tra nút chạy 10 phép kiểm tra cùng lúc thay vì 5 và bắt đầu ngay khi phiên bản thử sẵn sàng, không phải sau 2 giây cố định.
- Đã sửa: trên máy chậm, phiên bản thử có thể mất hơn 2 giây để khởi động; khi đó mọi nút đều lỗi và các nút đang hoạt động có thể bị thay.
- Đã sửa: kiểm tra nút dùng các cổng cục bộ cố định; khi chương trình khác hoặc một lần kiểm tra thứ hai giữ một cổng, cả lần kiểm tra bị lỗi. Giờ nó chọn cổng trống.
- Đã sửa: một lần tải chỉ nhỏ giọt (như một số bộ lọc gây ra) không có giới hạn thời gian và có thể giữ một lần kiểm tra hàng giờ. Giờ mọi lần tải từ GitHub dừng sau một thời gian định sẵn và thử nguồn kế tiếp.
- Đã sửa: nhật ký hoạt động của cửa sổ tăng không giới hạn khi mở nhiều ngày; giờ nó giữ 2000 dòng cuối.
- Thay đổi: nhật ký trình theo dõi giờ hiện kết quả của lần kiểm tra lại 30 giây sau khi một nút lỗi.
- Bảo mật: bản dựng phát hành dùng softprops/action-gh-release 3.0.4, và việc kiểm tra phát hành giờ từ chối mọi GitHub Action không ở bản mới nhất.

## 1.5.2 (2026-11-09)

**Vì sao nên cập nhật:** kiểm tra tốc độ nhanh hơn, Thay tất cả giữ lại các nút nhanh của bạn, và trình theo dõi nền trở lại sau khi bạn thoát nó.

- Đã sửa: sau khi Thoát trong menu khay, mở Reality Hop không khởi động lại trình theo dõi nền (và biểu tượng khay của nó). Giờ thì có, khi "chạy nền khi đăng nhập" đang bật.
- Đã sửa: Thay cả 6 trong Ứng viên thay mọi ô ngay cả khi có ít ứng viên nhanh hơn, và có thể đặt vào các nút không gửi lại gì trong kiểm tra tốc độ. Giờ nó chỉ dùng các nút đạt tốc độ tối thiểu và chỉ thay đúng số ô đó; nút không phản hồi được tính là 0 Mbps.
- Đã sửa: Ứng viên không đóng sau Thay tất cả khi việc kiểm tra chạy trong lúc đường hầm vừa khởi động lại vẫn đang lên. Giờ nó chờ đường hầm, luôn đóng, và hiện ô bị lỗi trong cửa sổ chính.
- Đã sửa: cửa sổ đôi khi kiểm tra đường hầm PC hai hoặc ba lần sau một thao tác: trình theo dõi gửi lại cho cửa sổ chính kết quả trước đó của nó.
- Thay đổi: kiểm tra tốc độ chạy trước tối đa 8 nút cùng lúc; chỉ những nút không đánh giá được mới có bài kiểm tra riêng. Quét 40 nút mất khoảng 35 giây thay vì 41 đến 56 giây.
- Thay đổi: quy tắc Split Tunnel của PIA cho rh-core.exe chỉ cần khi All Other Apps được đặt là Use VPN. Phần cài đặt và các hướng dẫn giờ đã ghi điều này.

## 1.5.1 (2026-11-09)

**Vì sao nên cập nhật:** Reality Hop giờ chọn nút theo tốc độ tải xuống, không chỉ theo ping, nên VPN của bạn không còn đi qua nút chỉ cho 1 đến 5 Mbps.

- Đã sửa: nút có ping thấp nhất luôn nhận lưu lượng, ngay cả khi nó chỉ tải ở 1 đến 5 Mbps. Mỗi lần tìm nút (Thay, Thay tất cả, Ứng viên, Cứu, lần cài đặt đầu) giờ cũng đo tốc độ tải qua từng nút hoạt động và đặt các nút đạt ít nhất 100 Mbps lên trước.
- Thay đổi: khi đường truyền của bạn chậm hơn 100 Mbps, một nút cần đạt 70% nút nhanh nhất trong 24 giờ qua (ít nhất 50 Mbps). Trên đường truyền 100 Mbps, nút tốt nhất cho khoảng 93 Mbps, nên mức cố định 100 sẽ loại mọi nút.
- Thay đổi: mỗi 6 giờ, kiểm tra nền cũng đo các nút đang dùng. Nút dưới mức tối thiểu ở hai lần kiểm tra liên tiếp được thay bằng nút dự phòng đạt mức đó; nếu không có nút dự phòng như vậy, không có gì thay đổi. Mỗi lần kiểm tra tải tới khoảng 75 MB cho mỗi nút.
- Thay đổi: mức tối thiểu là `min_mbps` trong settings.json (mặc định 100; 0 tắt kiểm tra tốc độ).
- Thay đổi: phần cài đặt và hướng dẫn VPN giờ hiện quy tắc Split Tunnel của PIA: rh-core.exe đặt là Bypass VPN. Không có nó, VPN không thể kết nối.

## 1.5.0 (2026-11-09)

**Vì sao nên cập nhật:** bịt một lỗi chèn lệnh trong phần cài đặt, giữ tên trang web khỏi báo cáo sự cố, và làm việc khởi động lại đường hầm cùng các lần kiểm tra nhanh hơn.

- Bảo mật: tên thư mục hoặc tên người dùng có dấu nháy đơn kiểu chữ in (’) kết thúc một lệnh PowerShell trong dấu nháy. Việc cài đặt khi đó lỗi với "the UAC prompt was declined", và một tên thư mục được tạo có chủ đích có thể chạy lệnh của nó với quyền quản trị. Giờ mọi ký tự nháy đều được thoát.
- Bảo mật: báo cáo sự cố để lộ các tên trang web kết thúc bằng .sh, .md, .py, .zip, .pub hoặc .new (ví dụ crt.sh). Giờ chúng được thay như mọi trang web khác.
- Đã sửa: Thêm khóa vào router không lưu khóa máy chủ của router khi đường dẫn thư mục cài đặt có dấu cách (mặc định C:\Program Files), và hoàn toàn không chạy từ thư mục có & trong tên.
- Đã sửa: trên các bản dựng Windows mới, Reality Hop không biết chương trình nào đang giữ cổng 2080. Giờ nó đọc danh sách cổng đang lắng nghe của chính Windows.
- Đã sửa: khi bật tính năng router mà thiếu rh-core, việc thay nút chết dừng với lỗi 'ms'.
- Đã sửa: khi khởi động chậm, công tắc "Khởi động đường hầm cùng máy" hiện là tắt và phiên bản sing-box để trống.
- Đã sửa: Kiểm tra cập nhật làm cửa sổ Cài đặt bị treo cho tới khi GitHub phản hồi.
- Thay đổi: khởi động lại đường hầm nhanh hơn (từ 5.5 giây xuống 0.5 giây trong một thử nghiệm không có khởi động cùng máy).
- Thay đổi: Kiểm tra ngay giờ tra địa chỉ thoát một lần, trong lúc các nút được kiểm tra (từ khoảng 3 giây xuống 1 giây trong một thử nghiệm).
- Thay đổi: kiểm tra nền kiểm tra mỗi nút một lần, không phải hai lần, và không còn tra địa chỉ thoát.
- Thay đổi: hoạt ảnh của nút bấm Cập nhật dùng khoảng một phần ba thời gian xử lý so với trước.

## 1.4.4 (2026-11-06)

**Vì sao nên cập nhật:** nhật ký giờ cho thấy khi nào một thao tác đã xong.

- Thay đổi: mỗi thao tác của cửa sổ kết thúc bằng một dòng nhật ký, "done (N s)" hoặc "cancelled", nên một lần kiểm tra đã xong không còn trông như bị kẹt.

## 1.4.3 (2026-11-05)

**Vì sao nên cập nhật:** cửa sổ và biểu tượng khay giờ luôn hiện cùng trạng thái nút.

- Đã sửa: khi cửa sổ đang mở, biểu tượng của nó trên thanh tác vụ giữ kết quả cũ sau khi trình theo dõi kiểm tra lại nút hoặc khởi động lại đường hầm, nên nó có thể màu đỏ trong khi khay màu xanh lá. Giờ cửa sổ kiểm tra lại ngay khi khay hiện điều gì khác.
- Đã sửa: khi các nút đã thay đổi từ lần đóng cửa sổ gần nhất, cửa sổ mở ra với kết quả của các nút cũ. Giờ nó bắt đầu bằng "đang kiểm tra".
- Thay đổi: các nút bấm bên dưới Cài đặt (Kiểm tra cập nhật, Chạy lại cài đặt, Đổi router, Gỡ cài đặt) có đường viền chuyển đỏ khi rê chuột.
- Thay đổi: thuộc tính tệp của exe giờ có mô tả.

## 1.4.2 (2026-11-04)

**Vì sao nên cập nhật:** sửa hộp thoại sập mà một số người thấy khi cập nhật lên 1.4.1, giữ biểu tượng khay luôn mới sau khi sửa chữa, và làm ít việc hơn những gì sandbox chống virus gắn cờ.

- Đã sửa: cập nhật từ 1.4.0 có thể hiện "Error -5 while decompressing data". Bản chuyển cài đặt sang thư mục chương trình giờ dừng các tiến trình Reality Hop khác trước rồi khởi động lại chúng từ exe mới. Mọi bản cập nhật giờ dừng chúng trước khi thay exe.
- Đã sửa: sau khi trình theo dõi thay nút chết hoặc khởi động lại đường hầm PC, biểu tượng khay vẫn hiện các nút cũ đã chết cho tới lần kiểm tra mỗi giờ kế tiếp. Giờ nó kiểm tra các nút đang chạy và cập nhật biểu tượng ngay.
- Đã sửa: trên một số máy, việc cài đặt lỗi với "Access is denied" khi chuyển thư mục chương trình mới vào chỗ (trình quét virus vẫn đang đọc các tệp mới). Giờ Reality Hop chờ quét xong và, nếu cần, chuyển từng tệp một.
- Đã sửa: việc sửa mục trong Control Panel không còn phụ thuộc vào việc dọn tệp cũ có thành công hay không.
- Công cụ bảo mật có ít thứ để gắn cờ hơn:
  - rh-core kiểm tra chứng chỉ theo danh sách gốc Mozilla của chính sing-box (sing-box 1.12 trở lên), nên Windows không còn thêm chứng chỉ gốc thay cho nó.
  - Việc tải xuống dùng danh sách gốc Mozilla đi kèm Reality Hop, không phải yêu cầu web của PowerShell, trên Windows mới cài.
  - Các bước cần quyền quản trị chạy dưới dạng văn bản PowerShell đọc được, không phải lệnh đã mã hóa.
  - Tiến trình đường hầm được kiểm tra và dừng trực tiếp, không qua `tasklist` và `taskkill`. Việc kiểm tra cũng nhanh hơn.

## 1.4.1 (2026-11-04)

**Vì sao nên cập nhật:** Reality Hop khởi động sớm hơn khoảng 90 giây sau khi đăng nhập, mở trong chưa đầy một giây, và gỡ cài đặt sạch sẽ.

- Khởi động nhanh hơn khi đăng nhập: trình theo dõi nền giờ khởi động từ một tác vụ Task Scheduler vài giây sau khi đăng nhập, không phải từ thư mục Startup (muộn hơn khoảng 90 giây trên máy bận). Nó chạy dưới tên bạn, không nâng quyền. Lần kiểm tra nút đầu tiên vẫn chờ 90 giây, nên mạng chưa sẵn sàng không bị tính là nút chết.
- Mở nhanh hơn: Reality Hop giờ chạy từ thư mục chương trình của nó (`RealityHop.exe` cùng `app-<version>`), nên không có gì được giải nén vào `%TEMP%` ở mỗi lần khởi động. Cửa sổ mở trong khoảng 0.3 giây thay vì 1 giây trở lên, và lần khởi động đầu sau khi cập nhật không còn chờ khoảng 13 giây để quét virus các tệp đã giải nén.
- Đã sửa: trình theo dõi chạy lâu có thể mất các tệp đã giải nén vì công cụ dọn tệp tạm, và cập nhật router khi đó lỗi với "No such file or directory".
- Bản cập nhật vẫn là một tệp `RealityHop.exe` duy nhất. Reality Hop kiểm tra SHA-256 của nó, rồi exe mới đặt thư mục chương trình của mình cạnh thư mục đang chạy. Lần khởi động đầu sau bản cập nhật này tự chuyển đổi bản cài của bạn.
- Đường hầm PC giờ chạy ở mức ưu tiên bình thường, không phải dưới bình thường. Các bản cài hiện có được hỏi một lần (một lời nhắc UAC).
- Đã sửa: gỡ cài đặt khi cửa sổ Reality Hop đang mở để lại thư mục chương trình. Giờ việc gỡ cài đặt dừng mọi tiến trình Reality Hop trước, và cũng xóa những gì Windows lưu về ứng dụng (mục biểu tượng khay, bộ đệm ô menu Start, bộ đệm tên, số lần dùng).
- Đã sửa: bản cài do 1.0.x tạo giữ một mục trong Control Panel trỏ tới thư mục đã mất, nên "Uninstall a program" bị lỗi. Mục này được sửa ở lần đầu cửa sổ mở.
- Đã sửa: trên Windows mới cài, phần cài đặt có thể lỗi với "CERTIFICATE_VERIFY_FAILED". Giờ Reality Hop để Windows lấy chứng chỉ gốc còn thiếu rồi thử lại.
- Các hộp thoại gỡ cài đặt hiện biểu tượng Reality Hop, không phải chiếc lông vũ của Tk.
- Tài liệu: Control Panel > Programs > Uninstall a program được liệt kê là một cách gỡ cài đặt.

## 1.4.0 (2026-11-02)

**Vì sao nên cập nhật:** thay một nút giờ luôn khởi động lại đường hầm PC, và nút vừa chết trong đường hầm của bạn không được đề nghị lại.

- Đã sửa: khi không liên lạc được router, "Sửa nút này", "Thay tất cả" và các nút bấm trong Ứng viên dừng trước khi khởi động lại đường hầm PC. Giờ đường hầm PC vẫn khởi động lại, và trạng thái cho biết router chưa được cập nhật.
- Đã sửa: nút bị lỗi trong đường hầm PC của bạn có thể quay lại làm ứng viên ngay sau khi bạn thay nó. Giờ những nút như vậy bị bỏ qua trong 12 giờ, hoặc cho tới khi chúng hoạt động lại trong đường hầm của bạn.
- Ứng viên tự ping và kiểm tra 40 nút nhanh nhất khi mở. Nút bấm "Kiểm tra 40 nút nhanh nhất" đã bị bỏ; "Ping và kiểm tra lại" làm cả hai việc.
- "Đặt các nút đã chọn vào ô" giờ khởi động lại đường hầm, kiểm tra các ô và đóng Ứng viên khi chúng hoạt động, như các nút bấm thay khác.
- Danh sách đã chọn trong Ứng viên hiện mũi tên thật (vless-1 ← nút).

## 1.3.9 (2026-11-02)

**Vì sao nên cập nhật:** đặt một nút vào ô từ Ứng viên giờ có hiệu lực ngay.

- Đã sửa: "Đặt nút này vào vless-N" (bấm chuột phải trong Ứng viên) và các nút bấm vless-1 đến vless-6 chỉ ghi cấu hình. Giờ chúng khởi động lại đường hầm, kiểm tra ô, và đóng cửa sổ khi nút hoạt động.

## 1.3.8 (2026-11-02)

**Vì sao nên cập nhật:** cuộn bằng bàn di chuột hoạt động, và thay nút từ Ứng viên chỉ đặt vào các nút hoạt động.

- Đã sửa: bàn di chuột không cuộn được cửa sổ khi nó quá nhỏ so với nội dung.
- Đã sửa: "Thay cả 6 bằng 6 nút tốt nhất" trong Ứng viên có thể đặt vào các nút chưa kiểm tra và không hoạt động. Giờ nó chỉ dùng các nút đã kiểm tra là hoạt động và kiểm tra trước khi có quá ít nút đạt.
- Đã sửa: "Thay cả 6 bằng 6 nút tốt nhất" giờ khởi động lại đường hầm, kiểm tra từng ô, đổi thêm một lần nút bị lỗi, và đóng cửa sổ khi tất cả hoạt động.

## 1.3.7 (2026-10-31)

**Vì sao nên cập nhật:** cửa sổ mở mà không nhấp nháy.

- Đã sửa: cửa sổ và các hộp thoại nháy hai lần khi mở. Giờ chúng hiện một lần, đã vẽ đầy đủ.

## 1.3.6 (2026-10-31)

**Vì sao nên cập nhật:** thư mục cài đặt gọn gàng hơn.

- Các biểu tượng khay giờ nằm trong thư mục riêng `tray-icons`. Những biểu tượng cũ trong thư mục chính được tự động xóa.

## 1.3.5 (2026-10-30)

**Vì sao nên cập nhật:** các bản sửa bảo mật cho kết nối router và trình cài đặt, các thao tác chờ tới lượt, và trình theo dõi nền dùng ít bộ nhớ hơn.

- Bảo mật: khóa máy chủ SSH của router giờ thực sự được kiểm tra. Trong thư mục có dấu cách trong tên, như Program Files, nó không bao giờ được lưu, nên một thiết bị khác ở địa chỉ của router không bị phát hiện.
- Bảo mật: khi máy tính khác hoặc router đổi các nút của router, máy này chỉ theo các nút qua được cùng những kiểm tra như danh sách nút công cộng, và không lấy gì khác từ cấu hình của router.
- Bảo mật: các chương trình Windows được khởi động bằng đường dẫn đầy đủ, nên tệp cùng tên trong thư mục Tải xuống không thể chạy thay chúng.
- Bảo mật: báo cáo sự cố cũng ẩn tên trang web không có cổng, tên có ký tự đại diện, ID ngắn và thư mục của người dùng khác.
- Bảo mật: bản dựng phát hành dùng công cụ và action đã ghim phiên bản.
- Các thao tác giờ xếp hàng. Bấm Cập nhật, hoặc bất cứ thứ gì khác, trong lúc kiểm tra và nó chạy khi việc kiểm tra xong.
- Bấm ra ngoài một nút sẽ bỏ tô sáng nút đó.
- Trình theo dõi nền không tải mã cửa sổ và trả bộ nhớ lại cho Windows khi rảnh.
- Gỡ cài đặt với "giữ cài đặt của tôi" giờ xóa chương trình, và lần cài sau khởi động bình thường.
- Gỡ cài đặt kèm xóa dữ liệu của bạn và tắt đường hầm router cũng gỡ khóa của máy này khỏi router.
- Đã sửa: việc lưu có thể lỗi khi tiến trình kia đọc cùng tệp, tính năng tự sửa của router có thể bị khóa cho tới khi khởi động lại, Bắt đầu có thể để khởi động cùng máy ở trạng thái tắt trên Windows không phải tiếng Anh, và bộ đệm biểu tượng khay có thể tăng không giới hạn.

## 1.3.4 (2026-10-30)

**Vì sao nên cập nhật:** biểu tượng khay giờ khớp với cửa sổ.

- Khi cửa sổ đang mở, biểu tượng khay hiện cùng vòng nút và trạng thái như cửa sổ, và giữ kết quả đó sau khi bạn đóng cửa sổ. Trước đây nó cứ hiện lần kiểm tra mỗi giờ gần nhất.

## 1.3.3 (2026-10-30)

**Vì sao nên cập nhật:** đổi kích thước cửa sổ mượt mà, và không có gì bị cắt khi cửa sổ hẹp.

- Việc đổi kích thước không còn giật. Nội dung ổn định vào chỗ khi bạn tạm dừng kéo.
- Trong cửa sổ hẹp, gợi ý ở các ô xuống dòng, bảng nút giữ trạng thái đọc được, và bộ đếm 24 giờ chuyển sang dòng riêng. Nhãn trạng thái ẩn đi khi các nút bấm ở đầu trang cần chỗ. Chiều rộng cửa sổ nhỏ nhất giờ là 1060.
- Nút bấm Cập nhật có một con rắn RGB chạy quanh và một vệt sáng lướt qua.
- Màu đỏ đậm hơn trong toàn ứng dụng. Liên kết và trạng thái lỗi giữ màu sáng hơn, nên vẫn dễ đọc.
- Nút bấm Cập nhật lại hiện chú thích.

## 1.3.2 (2026-10-29)

**Vì sao nên cập nhật:** cửa sổ chính giờ có thể thu nhỏ hơn.

- Cửa sổ thu nhỏ tới 1000x560. Khi nó thấp hơn nội dung, thanh bên và vùng chính cuộn riêng, bằng con lăn chuột hoặc thanh cuộn.

## 1.3.1 (2026-10-29)

**Vì sao nên cập nhật:** trang chào mừng của phần cài đặt giải thích rõ hơn Reality Hop giúp ích ở đâu.

- Trang chào mừng nêu thêm những nơi chặn VPN: Wi-Fi công cộng, và các nước lọc internet như Trung Quốc, Nga hoặc Iran. Trang ngụy trang ví dụ là cloudflare.com.
- Nó cũng nhắc bạn kiểm tra xem VPN có được phép ở nước bạn đang ở hay không.

## 1.3.0 (2026-10-29)

**Vì sao nên cập nhật:** các bước router chỉ chạy trên mạng của chính router của bạn, bản cập nhật cho thấy điều gì đã thay đổi trong một cửa sổ rõ ràng, và mỗi nút bấm tự giải thích.

- **Chỉ router của bạn.** Trước mỗi bước router (Đẩy, Kiểm tra trên router, Kiểm tra ngay, các lần sửa nền), Reality Hop kiểm tra máy này có ở trên mạng của router của nó không: địa chỉ của router phải phản hồi, với địa chỉ phần cứng như lúc thiết lập. Khi xa nhà, các bước router được bỏ qua ngay thay vì chờ hết thời gian, và không gì được gửi tới router của mạng khác. Đường hầm PC vẫn hoạt động.
- **Đổi router** trong Cài đặt: cho router mới hoặc đã đặt lại. Nó quên router cũ và mở các bước router của phần cài đặt.
- **Cửa sổ cập nhật.** Bản phát hành mới mở một cửa sổ khi khởi động với những thay đổi trong mọi phiên bản kể từ bản của bạn, cùng **Cài bản cập nhật** hoặc **Để sau**. Nút bấm Cập nhật ở yên trên cùng.
- **Trợ giúp khi rê chuột.** Mỗi nút bấm cho thấy nó làm gì khi bạn giữ chuột trên đó.
- **Kiểm tra đường hầm PC** trong Ứng viên: sau khi đặt nút vào ô và khởi động lại, kiểm tra đường hầm PC mà không cần quay lại cửa sổ chính.
- Đường dẫn menu trong ứng dụng dùng mũi tên (Cài đặt → Multi-Hop).

## 1.2.0 (2026-10-28)

**Vì sao nên cập nhật:** Reality Hop giờ được dựng bằng Python và công cụ dựng mới nhất, và mỗi bản phát hành được kiểm tra điều đó trước khi ra mắt.

- Dựng bằng Python 3.15 (trước là 3.14), PyInstaller và Pillow mới nhất, và GitHub Actions mới nhất (Node.js 24).
- Bản phát hành không còn có thể ra mắt với công cụ lỗi thời: việc kiểm tra công cụ dựng chạy đầu tiên trong quy trình phát hành và trước khi đẩy thẻ phiên bản, và chặn bản phát hành cho tới khi chúng được cập nhật.

## 1.1.4 (2026-10-28)

**Vì sao nên cập nhật:** báo cáo sự cố dễ đọc hơn, cho bạn và cho người xem issue.

- **Báo cáo sự cố** được chia thành các phần rõ ràng: bảng thiết lập, rồi mọi sự cố tìm thấy trong nhật ký theo thứ tự thời gian, rồi nhật ký trình theo dõi, cửa sổ và bộ máy đường hầm, và phần chú giải những gì đã ẩn ở cuối.
- Nhật ký bộ máy đường hầm hiện mỗi lỗi lặp lại một lần, kèm số lần xảy ra và từ khi nào, thay vì nhiều dòng gần giống nhau. ID kết nối và số cổng cục bộ được bỏ đi.
- Cửa sổ báo cáo ghi "redacted" cho dữ liệu cá nhân mà nó bỏ đi.

## 1.1.3 (2026-10-28)

**Vì sao nên cập nhật:** nhiều máy tính có thể dùng chung một router mà không ghi đè lên nhau, và chương trình chặn cổng 2080 được nêu tên ngay.

- **Nhiều máy tính, một router.** Router giờ giữ bộ nút và danh sách thiết bị đang chạy. Khi máy khác đã đẩy (hoặc router tự sửa), Kiểm tra ngay, Kiểm tra trên router, một lần sửa và mỗi lần kiểm tra nền đưa các nút của router vào cả hai cấu hình và đường hầm PC, thay vì đẩy bộ cũ hơn của máy này đè lên. Một lần đẩy thay 6 nút trên router; không gì được thêm hai lần. Danh sách thiết bị cũng dùng chung: đặt một lần trên bất kỳ máy nào.
- Ô router chỉ ghi "Cấu hình cũ" khi máy này có thay đổi mà router chưa chạy.
- **Đường hầm PC bị chương trình khác chặn trên cổng 2080.** Khởi động lại không còn lặp một phút rồi kết thúc bằng "did not come back"; nó cho biết ngay chương trình nào giữ cổng và cần làm gì. Đường hầm của các bản thử trước 1.0 (`sb-core.exe`, khởi động cùng máy bằng tác vụ đã lên lịch riêng) giờ được phần cài đặt gỡ bỏ, trong cùng lời nhắc UAC.

## 1.1.2 (2026-10-28)

**Vì sao nên cập nhật:** Reality Hop vẫn tìm được nút khi GitHub bị chặn ở nơi bạn ở, và phần tổng quan dễ đọc hơn.

- **Danh sách nút khi GitHub bị chặn.** Các nguồn được thử theo thứ tự này: GitHub trực tiếp, GitHub qua đường hầm của chính bạn (một nút hoạt động là đủ), các máy chủ nhân bản jsDelivr, router (chỉ khi bật tính năng router), rồi bản tốt gần nhất đã lưu trên đĩa. Cũng xử lý được việc tải bị đứng giữa chừng, như các bộ lọc DPI gây ra.
- **Cập nhật sing-box và ứng dụng** cũng thử lại qua đường hầm. Việc kiểm tra SHA-256 không đổi.
- **Sửa: kiểm tra nút trực tuyến** chuyển sang các nút từng hoạt động khi không tới được danh sách trực tuyến hoặc danh sách không có nút hoạt động, thay vì dừng với lỗi.
- **Chỉ PC:** khi tải danh sách nút lỗi, nó không còn cố liên lạc router qua SSH (phí tới 10 giây).
- Mỗi lần quét chỉ giữ các dòng dùng được của danh sách nút 18 MB (khoảng 4.5 MB).
- **Tổng quan:** "Bấm Kiểm tra trên router" trong ô router giờ là liên kết chạy bài kiểm tra; "bấm Đẩy lên router" chạy việc đẩy. Chú giải và bộ đếm viết hoa chữ đầu (PIA rớt, Đã thay nút, Khởi động lại đường hầm; Số lần PIA rớt, Số lần thay, Số lần khởi động lại, Số lần cứu), và gợi ý ở các ô cũng vậy (Các lần kiểm tra mỗi giờ chờ khi cửa sổ này đang mở).

## 1.1.1 (2026-10-28)

**Vì sao nên cập nhật:** các thao tác sửa nút rõ ràng hơn, một cách sửa mới từ các nút từng hoạt động, chú giải 24 giờ dễ đọc, và giấy phép mới.

- **Giấy phép:** giờ là CC BY-NC-ND 4.0 thay vì PolyForm Noncommercial 1.0.0. Bạn có thể chia sẻ Reality Hop nguyên vẹn và có ghi công (Reality Hop của KillerKingSolo, sing-box của SagerNet, FastNodes của rtwo2); không được phép có bản sửa đổi và sử dụng thương mại. Xem [LICENSE](../../../LICENSE).
- **Việc sửa nút cho biết nó làm gì.** Bấm chuột phải vào một nút, hoặc dùng phần Nút:
  - **Sửa: kiểm tra nút trực tuyến**: kiểm tra các nút nhanh nhất từ danh sách trực tuyến và đổi sang nút tốt nhất.
  - **Sửa: nút từng hoạt động** (mới): kiểm tra lại kho nút và đổi sang nút tốt nhất. Hữu ích khi không tới được danh sách trực tuyến.
  - **Sửa: đổi nhanh, không kiểm tra**: chỉ đặt nút phản hồi nhanh nhất vào cấu hình, không kiểm tra hay khởi động lại.

  Chúng thay cho "Thay nút đã chọn · chỉ cấu hình / đã kiểm tra".
- **Kích thước cửa sổ:** cửa sổ mở đủ cao cho toàn bộ thanh bên, nên nút bấm Cài đặt không còn bị cắt (không bao giờ cao hơn màn hình).
- **24 giờ qua:** Cứu giờ có màu tím, nên không còn giống PIA rớt (đỏ). Chú giải viết hoa chữ đầu.

## 1.1.0 (2026-10-28)

**Vì sao nên cập nhật:** mọi thứ Reality Hop lưu giờ nằm trong một thư mục chỉ bạn mở được, một dòng hỏng trong danh sách nút công cộng không còn làm dừng mọi lần quét, và một số lỗi sập cùng hướng dẫn sai đã được sửa.

- **Một thư mục cho mọi thứ.** Cài đặt, cấu hình, kho nút, nhật ký và bộ máy đường hầm (`rh-core.exe`) giờ nằm trong thư mục cài đặt cùng `RealityHop.exe` (mặc định `C:\Program Files\RealityHop`), không phải trong `%LOCALAPPDATA%\RealityHop`. Phần cài đặt có thể cài vào **thư mục khác** (bước Cài đặt → Thay đổi...). Sau khi cập nhật, cửa sổ đề nghị một lần chuyển bản cài hiện có tới đó (một lời nhắc quản trị; đường hầm dừng vài giây và khởi động cùng máy đi theo).
- **Thư mục cài đặt chỉ của riêng bạn.** Chỉ người dùng Windows của bạn, SYSTEM và quản trị viên mở được, vì nó chứa khóa SSH của router, khóa của các nút và khóa bí mật API. Trước đây, mọi tài khoản trên máy đều đọc được Program Files.
- **Tên:** Reality Hop, có dấu cách, ở mọi nơi bạn thấy: cửa sổ, khay, menu Start, tìm kiếm Windows và Ứng dụng & tính năng. Các lối tắt ở menu Start, màn hình nền và đăng nhập được đổi tên cho khớp. Task Manager cũng hiện tên này. Tên tệp và thư mục vẫn là `RealityHop` (`RealityHop.exe`, thư mục cài đặt, kho mã GitHub).
- **Chỉ router (mới):** câu hỏi về router trong phần cài đặt có câu trả lời thứ ba, **Chỉ router**, cũng có trong Cài đặt. Khi đó không gì chạy trên kết nối của máy này: router đưa các thiết bị bạn đánh dấu qua đường hầm, hoặc, với công tắc mới **Mọi thiết bị trong mạng chính** (phần cài đặt và Router → Thiết bị), mọi thiết bị trên Wi-Fi chính và LAN của router, kể cả máy này. Mạng khách và IoT giữ nguyên. Ở chế độ này các bài kiểm tra nút chạy trên router, vì lưu lượng của chính máy này có thể đi qua đường hầm, và IPv6 của mạng chính bị từ chối để không gì đi vòng qua đường hầm.
- **Phiên bản sing-box trong cửa sổ:** bên dưới tên, ví dụ `sing-box 1.13.2 · stable` hoặc `sing-box 1.15.0-alpha.13 · test build`.
- **Bản sửa bảo mật cho router:** sing-box trên router lắng nghe lưu lượng được chuyển hướng ở mọi địa chỉ, nên bất kỳ thiết bị nào trong mạng của bạn cũng có thể kết nối tới cổng 7895 của router và khiến sing-box tự gọi chính nó. Quy tắc tường lửa của router giờ bỏ mọi gói gửi thẳng tới cổng đó (lưu lượng được chuyển hướng giữ cổng thật của nó). Bấm **Đẩy lên router** một lần sau khi cập nhật để cài quy tắc này.
- **Biểu tượng thanh bên:** Nút (quả địa cầu), Đường hầm PC (máy tính), Router (router) và Trợ giúp (dấu hỏi) dùng phông biểu tượng của chính Windows thay vì hình thoi, hình vuông, hình tam giác và dấu chấm.
- **Thanh cuộn:** con trượt chuyển đỏ hoàn toàn dưới con trỏ, không còn các vạch xám ở giữa.
- **Router → Thiết bị và phần cài đặt:** các bước giữ chỗ địa chỉ bị sai. Đúng là bảng điều khiển web GL.iNet → **CLIENTS**, rồi thanh gạt **Reserved IP** cạnh thiết bị.
- **Đã sửa:** một dòng sai định dạng trong danh sách nút (cổng như 99999) làm dừng mọi lần quét, thay và cứu.
- **Đã sửa:** vị trí nút có chữ cái ngoài bảng chữ Tây Âu (như Łódź) làm việc thay dừng giữa chừng, với cấu hình đã ghi nhưng chưa triển khai.
- **Đã sửa:** đặt ứng viên vào vless-5 hoặc vless-6 bị lỗi khi có ít hơn 6 nút đang dùng.
- **Đã sửa:** Cài lại (sửa chữa) trong Chạy lại cài đặt có thể làm hỏng bản cài do sao chép chương trình đè lên chính nó.
- **Đã sửa:** mở Reality Hop khi nó đã mở sẵn khởi động cửa sổ thứ hai; giờ nó đưa cửa sổ đang mở ra trước.
- **Đã sửa:** tên tài khoản hoặc thư mục có dấu nháy đơn (như O'Brien) làm hỏng việc cài đặt, khởi động cùng máy và các lối tắt. Ở bước cài đặt chạy với quyền quản trị, tên như vậy thậm chí có thể chạy như một lệnh.
- **Đã sửa:** ký tự ngoài ASCII hoặc `%` trong tên người dùng làm hỏng Thêm khóa vào router.
- **Xử lý danh sách nút an toàn hơn:** các nút trỏ tới máy này hoặc mạng cục bộ bị bỏ qua, và vân tay TLS không rõ chuyển về chrome.
- **Cài đặt an toàn hơn:** các số ngoài phạm vi (như kiểm tra mỗi 0 phút) bị giới hạn, và cài đặt, cấu hình cùng kho nút được ghi nguyên tử, nên cửa sổ và trình theo dõi không bao giờ đọc tệp ghi dở.
- **API điều khiển:** không trang web nào còn gọi được API cục bộ của đường hầm PC (nó luôn cần khóa bí mật). Áp dụng từ lần khởi động lại đường hầm kế tiếp.
- **Thiết bị của router:** chỉ chấp nhận địa chỉ trong mạng cục bộ (không có 999.1.1.1). Lưu và đẩy chờ thao tác đang chạy thay vì lặng lẽ thất bại.
- **Báo cáo sự cố** giờ cũng thay các trang web trong nhật ký của sing-box (host-N), độ lệch múi giờ của nó, và địa chỉ MAC viết dạng aabb.ccdd.eeff.
- README: biểu đồ **Star History** và ảnh chụp cửa sổ Thiết bị cùng Cài đặt.

## 1.0.4 (2026-10-27)

**Vì sao nên cập nhật:** biểu tượng khay giờ hiện trên thanh tác vụ thay vì bị ẩn, và bạn có thể đổi thiết bị nào dùng đường hầm router mà không cần chạy lại phần cài đặt.

- **Biểu tượng khay hiển thị:** Windows 11 giấu mọi biểu tượng khay mới sau mũi tên `^`, và việc chuyển Reality Hop vào Program Files ở 1.0.2 được tính là mới, nên biểu tượng có vẻ bị mất. Giờ Reality Hop hiện biểu tượng trên thanh tác vụ ở lần chạy đầu. Nếu sau đó bạn tự ẩn nó (Cài đặt Windows → Cá nhân hóa → Thanh tác vụ → Biểu tượng khay hệ thống khác), lựa chọn của bạn được giữ.

- **Router → Thiết bị** (cửa sổ mới): mọi thiết bị router biết, với các thiết bị trong đường hầm được đánh dấu. Đánh dấu để thêm, bỏ dấu để gỡ, hoặc nhập một địa chỉ. **Lưu và đẩy** gửi danh sách tới router.
- Cùng cửa sổ đó giải thích cách giữ một thiết bị ở một địa chỉ, thứ mà router dựa vào. Tắt địa chỉ MAC Wi-Fi thay đổi ("riêng tư" hoặc "ngẫu nhiên") trên điện thoại cho mạng của bạn, rồi giữ chỗ địa chỉ của nó trong bảng điều khiển GL.iNet (CLIENTS, thanh gạt Reserved IP cạnh thiết bị). Có liên kết mở bảng điều khiển.
- README: hình minh họa rõ hơn về đường đi của lưu lượng, và ảnh chụp ứng dụng.

## 1.0.3 (2026-10-27)

**Vì sao nên cập nhật:** Reality Hop dễ tìm hơn, và giờ nói rõ các nút của nó đến từ đâu.

- **Menu Start và tìm kiếm Windows:** một lựa chọn trong phần cài đặt (bước Cài đặt) và trong Cài đặt, mặc định bật. Nhấn phím Windows và gõ Reality Hop. Cũng có **biểu tượng màn hình nền** tùy chọn. Cả hai đi theo chương trình khi nó chuyển chỗ hoặc cập nhật, và Gỡ cài đặt xóa chúng.
- **Các nút đến từ đâu** giờ có liên kết ở mọi nơi bạn gặp Reality Hop: trang chào mừng của phần cài đặt, Cài đặt, README và mọi trang phát hành. Reality Hop lấy các nút từ danh sách công cộng [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes) và tự kiểm tra từng nút trước khi dùng. Bộ máy đường hầm là [SagerNet/sing-box](https://github.com/SagerNet/sing-box).
- **Cài đặt** có liên kết tới nhật ký thay đổi này ("Có gì mới") và tới trang dự án.

## 1.0.2 (2026-10-27)

**Vì sao nên cập nhật:** bấm **Cập nhật** trong 1.0.0 hoặc 1.0.1 có thể khiến Reality Hop hỏng một nửa cho tới khi bạn khởi động lại nó: biểu tượng cửa sổ biến thành chiếc lông vũ mặc định của Python, ô đường hầm PC ghi "Cần khởi động lại", **Khởi động lại đường hầm** báo đường hầm không trở lại (dù nó đang chạy), và Windows hiện "Failed to remove temporary directory". Bản này sửa điều đó và chuyển Reality Hop vào Program Files.

- **Sửa việc cập nhật:** RealityHop.exe là chương trình một tệp, tự giải nén vào thư mục tạm khi khởi động. Khi phiên bản cũ khởi động bản mới, bản mới chiếm thư mục tạm của bản cũ thay vì giải nén của chính nó, và Windows xóa thư mục đó khi bản cũ đóng. Mọi lần khởi động lại do chính Reality Hop thực hiện (sau khi cập nhật, từ khay, từ Cài đặt) giờ cho tiến trình mới một khởi đầu sạch.
- **Cài vào `C:\Program Files\RealityHop`** thay vì `%LOCALAPPDATA%\Programs\RealityHop`. Việc cài đặt hỏi một lời nhắc UAC. Nó cũng cấp cho người dùng Windows của bạn quyền sửa đổi trên riêng thư mục đó, nên các bản cập nhật sau vẫn cài lặng lẽ. Chương trình không bao giờ chạy với quyền quản trị.
- **Chuyển từ 1.0.0 hoặc 1.0.1:** lần đầu bạn mở cửa sổ sau bản cập nhật này, Reality Hop đề nghị tự chuyển vào Program Files (một lời nhắc UAC). Nó cũng cập nhật mục menu Start, khởi động khi đăng nhập và danh sách ứng dụng, và xóa thư mục cũ. Cài đặt, các nút và đường hầm đang chạy của bạn được giữ. Nếu bản cập nhật lên 1.0.2 đến qua trình theo dõi nền, hãy khởi động lại Reality Hop một lần (khay → Thoát, rồi mở từ menu Start) để bản đã sửa tiếp quản gọn gàng.
- **Trang phát hành:** mã kiểm SHA-256 của `RealityHop.exe` giờ được in trong ghi chú phát hành. Nó thay cho tệp tải riêng `RealityHop.exe.sha256`. GitHub cũng hiện mã kiểm cạnh tệp tải, và trình cập nhật tích hợp kiểm tra nó trước khi cài bất cứ thứ gì, nên việc cập nhật hoạt động y như trước.
- **Ghi chú phát hành** giờ lấy từ nhật ký thay đổi này: điều gì đã thay đổi và vì sao quan trọng, thay vì danh sách commit.

## 1.0.1 (2026-10-27)

**Vì sao nên cập nhật:** nếu VPN của bạn không kết nối được qua Reality Hop, đây có lẽ là nguyên nhân. Phần cài đặt không nói nên dùng giao thức VPN nào.

- **Hướng dẫn VPN:** trình hướng dẫn cài đặt, README và tài liệu giờ ghi rằng hãy đặt VPN của bạn là **OpenVPN qua TCP, cổng 443**. VPN tới Reality Hop qua proxy SOCKS5, và proxy SOCKS5 chỉ mang TCP, nên các kết nối UDP và WireGuard không đi qua được. Cổng 443 là cổng HTTPS thông thường, ít có khả năng bị chặn nhất.
- **Kiểm tra PIA** (trình hướng dẫn cài đặt, bước VPN) giờ kiểm tra cả bốn cài đặt PIA: giao thức OpenVPN, truyền tải TCP, cổng từ xa 443, và proxy SOCKS5 tại 127.0.0.1:2080. Nó cho bạn biết cái nào sai thay vì chỉ kiểm tra proxy.
- **Tệp cấu hình OpenVPN:** ví dụ giờ hiện đủ ba dòng bạn cần: `proto tcp`, `remote <server> 443`, `socks-proxy 127.0.0.1 2080`.

## 1.0.0 (2026-10-27)

Bản phát hành công khai đầu tiên.

**Cài đặt**
- Một tệp: tải `RealityHop.exe`, chạy nó, và trình hướng dẫn cài nó vào `%LOCALAPPDATA%\Programs\RealityHop` (chuyển vào Program Files ở 1.0.2). Không cần quyền quản trị, trừ một lời nhắc UAC nếu bạn muốn đường hầm khởi động cùng máy.
- Trình hướng dẫn tải sing-box (bản phát hành chính thức, có kiểm mã), tìm và kiểm tra 6 nút đầu tiên từ danh sách công cộng [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes), khởi động đường hầm và chỉ cách thiết lập ứng dụng VPN của bạn.
- Chọn sing-box **ổn định** (mặc định) hoặc **bản thử nghiệm** (beta, alpha).

**Giữ kết nối**
- Trình theo dõi nền (biểu tượng khay) kiểm tra từng nút qua đường hầm đang chạy mỗi 60 phút. Nút chết được kiểm tra lại hai lần trước khi bị thay, nên một lần kiểm tra bị rớt không làm bạn mất một nút đang hoạt động.
- Khi mọi nút đều chết, **Cứu** bổ sung từ kho nút, danh sách các nút từng hoạt động. Nó hoạt động ngay cả khi không tải được danh sách nút công cộng.
- Với PIA, Reality Hop theo trạng thái kết nối của chính PIA và sửa ngay khi PIA không thể kết nối lại.
- Khi đăng nhập, biểu tượng khay hiện ngay trạng thái đã biết gần nhất, rồi kiểm tra ngay khi đường hầm phản hồi, thay vì cứ xám.
- **Dừng / Bắt đầu** tắt mọi thứ khi bạn đi vắng, kể cả khởi động cùng máy.

**Router (tùy chọn, GL.iNet)**
- Đưa điện thoại, máy chơi game hoặc TV qua đường hầm mà không cần cài gì trên đó. Trình hướng dẫn dẫn bạn từng bước: khóa SSH, sing-box trên router, chọn thiết bị. Mật khẩu router của bạn được nhập vào `ssh` của chính Windows; Reality Hop không bao giờ thấy nó.
- Router tự sửa từ kho nút khi máy tính của bạn tắt.
- Tắt tính năng router và phần router biến mất.

**Cập nhật**
- Reality Hop tự cập nhật từ GitHub Releases và kiểm tra mã kiểm trước khi thay chương trình.
- sing-box tự cập nhật hằng ngày trên kênh của bạn, tách riêng với các bản phát hành Reality Hop.

**Xem và báo cáo**
- **Hiện tệp backend** thêm các nút bấm cho các thư mục `PC`, `Router` và `logs`: các cấu hình đang chạy, các kịch bản router và ba nhật ký.
- **Báo cáo sự cố** tạo bản sao ẩn danh của nhật ký, với địa chỉ, tên, khóa và bí mật được thay bằng ký hiệu, sẵn sàng đính kèm vào issue GitHub. Không gì được gửi tự động.

**Giấy phép:** PolyForm Noncommercial 1.0.0. Tự do sử dụng, thay đổi và chia sẻ; không dùng để bán hoặc cho mục đích thương mại.
