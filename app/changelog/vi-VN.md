# aLogs — patch notes (Tiếng Việt)

## 0.1.40

### Mới
- **aLogs bằng ngôn ngữ của bạn:** ứng dụng, mọi thứ nó hiển thị trên trò chơi, bản đồ và thông báo của Sanctum Helper, biểu tượng khay hệ thống, các cửa sổ cập nhật, trình cài đặt và các ghi chú cập nhật này, bằng cả 13 ngôn ngữ của trò chơi. **Dùng ngôn ngữ của trò chơi** (Cài đặt chung › Chung, bật theo mặc định) đi theo ngôn ngữ bạn đã chọn trong Aniimo, và thay đổi theo khi bạn đổi ngôn ngữ ở đó. Tắt mục này để tự chọn ngôn ngữ; khi đã đăng nhập, đó là ngôn ngữ của tài khoản AniiLogs của bạn, giống với ngôn ngữ của trang web, nên đổi ở một nơi sẽ đổi cả hai. Các tên trong trò chơi dùng đúng cách gọi của trò chơi trong ngôn ngữ đó.
- **Màn hình trò chơi được đọc ở mọi ngôn ngữ:** khi Aniimo đặt ở bất kỳ ngôn ngữ nào trong 13 ngôn ngữ của nó, aLogs giờ đọc các màn hình (thanh máu trùm, màn hình kết quả, Dữ Liệu Chiến Đấu, Mô Phỏng Chiến Đấu Holo, Trộm Trứng, Trang Cá Nhân của bạn) bằng chính ngôn ngữ đó, với từ ngữ của trò chơi, nên lượt chơi của bạn được ghi lại và gửi đi dù bạn chơi bằng ngôn ngữ nào. Không cần cài gì: khi Windows không có nhận dạng chữ cho ngôn ngữ đó (tiếng Thái, hoặc tiếng Trung, Nhật, Hàn và Nga khi chưa có OCR của Windows), aLogs đọc bằng bộ đọc chữ có sẵn của riêng nó. Tên người chơi giờ cũng được đọc bằng chữ Trung, Nhật và Thái.
- **Khi trò chơi chạy với quyền quản trị,** Bảng điều khiển và trang Sanctum Helper sẽ báo cho bạn: khi đó Windows không cho phím giữ và nút tay cầm của Sanctum Helper cùng các thao tác bấm tự động của aLogs tác động đến trò chơi. Hãy khởi động trò chơi bình thường, hoặc nhấn **Cho aLogs tác động đến trò chơi**: sau một lần Windows hỏi quyền quản trị, bộ đo và Sanctum Helper chạy với quyền quản trị cho đến khi trò chơi đóng (cửa sổ aLogs thì không bao giờ).
- **Cài đặt chung › Tài khoản:** tài khoản AniiLogs của bạn ở một nơi: đăng nhập và đăng xuất, nhân vật đã liên kết, ai có thể xem hồ sơ của bạn (Công khai, Tùy chỉnh hoặc Riêng tư), tên trang web dùng để hiển thị bạn, ai có thể xem Lượt của tôi, cho phép tìm bạn bằng tên hiển thị hay trên công cụ tìm kiếm, và Hiện trạng thái trực tuyến. Tất cả được lưu cùng tài khoản, nên Sửa hồ sơ trên trang web và aLogs luôn khớp nhau. (Trước đây nằm ở Bảng xếp hạng › Tài khoản và chỉ có trên trang web.)
- **Beta Menu › Formulas** (người thử nghiệm): các mục kiểm tra trong hướng dẫn công thức vẫn cần thử trong game, mỗi mục một thẻ: kỹ năng nào của Aniimo nào gây ra hiệu ứng, cần thử gì, cùng ô trả lời và ô bình luận. Câu trả lời của mọi người hiện ngay, nên bạn thấy còn gì cần thử.
- **Plug-in do người khác làm:** aLogs giờ có thể cài plug-in được làm bên ngoài aLogs, sau khi AniiLogs đã xem xét và ký. Mỗi plug-in có chỗ riêng ở thanh bên với công tắc và trang riêng, và khi có phiên bản mới đã duyệt, **Có bản cập nhật** hiện dưới tên: một cú nhấp để cài, không cần khởi động lại aLogs. Danh sách ở Cài đặt chung › Plug-in. Sanctum Helper là plug-in đầu tiên: các bản cập nhật của nó, kể cả bản đồ Sanctum mới, giờ có thể tự đến, giữa các lần cập nhật aLogs.
- **Chế độ nhà phát triển, cho người làm plug-in:** khởi động aLogs với `--dev-plugins` để chạy thêm plug-in chưa ký của riêng bạn từ `%LOCALAPPDATA%\aLogs\plugins-dev`. Một biểu ngữ cho biết chế độ đang bật, và không gửi gì lên bảng xếp hạng cho đến khi aLogs khởi động bình thường trở lại.
- **Sanctum Helper tự cập nhật:** giờ nó đến từ các bản phát hành riêng (github.com/AniiLogs/SanctumHelper) và nằm trong thư mục plug-in của aLogs như mọi plug-in. Khi AniiLogs duyệt bản phát hành mới, **Có bản cập nhật** hiện dưới tên của nó.
- **Chế độ nhà phát triển thêm Cài đặt chung › Plug-in:** với `--dev-plugins`, mở thư mục plug-in và tắt hẳn bất kỳ plug-in nào (không có chỗ ở thanh bên, không hiện gì trên game) cho đến khi bạn bật lại.
- **Tự cài plug-in đã duyệt:** Cài đặt chung › Plug-in liệt kê các plug-in AniiLogs đã duyệt. **Cài đặt** thêm một plug-in chỉ với một cú nhấp; nó có chỗ riêng ở thanh bên và cập nhật theo cùng cách. (Chế độ nhà phát triển vẫn thêm thư mục plug-in và các công tắc tắt hẳn một plug-in.)
- **Plug-in đã duyệt cập nhật ngay khi tác giả phát hành:** AniiLogs duyệt một plug-in một lần, và mỗi bản phát hành mới trong kho mã của nó sẽ hiện **Có bản cập nhật** dưới tên, được kiểm tra bằng dấu vân tay tệp do chính GitHub cung cấp. Phiên bản bị AniiLogs rút sẽ ngừng chạy cho đến bản tiếp theo.
- **Bản cập nhật plug-in xuất hiện trong khoảng 15 phút:** aLogs kiểm tra mỗi 15 phút, kể cả khi thu nhỏ hoặc ở khay hệ thống, và mỗi khi bạn mở Cài đặt chung › Plug-in hoặc trang của một plug-in.
- **Xem nhanh phiên bản của từng plug-in:** hiện dưới tên plug-in ở thanh bên ("v1.0.2"). Khi có bản cập nhật, thông báo cập nhật sẽ hiện thay vào đó.
- **Phiên bản aLogs cạnh tên ở thanh bên:** "v0.1.40", hoặc kèm số beta màu hổ phách trên bản beta ("v0.1.40 B14").
- **Giới thiệu › Kiểm tra cập nhật cũng kiểm tra mọi plug-in,** nên bản cập nhật của plug-in hiện dưới tên cùng lúc với của aLogs.
- **Aniimo Outings, một plug-in mới, đi kèm aLogs và được bật:** nó đọc màn hình phần thưởng khi Aniimo của bạn trở về từ chuyến đi chơi và gửi những gì chúng mang về cho AniiLogs để làm bảng rơi đồ. Nó không có mục ở thanh bên: nếu không muốn, hãy tắt nó trong Cài đặt chung › Plug-in; nó sẽ luôn tắt.

### Cải thiện
- **Sẵn sàng cho bản cập nhật Mùa 2 của Aniimo (10/12):** đồng hồ đo và bảng xếp hạng nhận biết các boss mới và đã thay đổi, các tuần Interlink kéo dài đến 18/1, và Sanctum Helper có bản đồ cho các bố cục Sanctum mới.
- **Mẹo để bản đồ Sanctum hiện ngay:** khi Cài Đặt › Hiển Thị › Chiếu Sáng Toàn Cục Tính Toán Trước trong trò chơi đang tắt, trang Sanctum Helper gợi ý bật nó. Khi đó trò chơi cho biết Sanctum đang tải, và Sanctum Helper hiện bản đồ ngay thay vì chờ nhận ra bản đồ nhỏ của bạn.
- **Sanctum Helper phân biệt các Sanctum trông giống nhau an toàn hơn:** khi hai bố cục trông giống nhau trên bản đồ nhỏ của bạn, nó so sánh những chỗ bản đồ của chúng khác nhau, và chờ thay vì đoán khi cả hai vẫn khớp với những gì bạn đã khám phá.
- **Báo cáo sự cố gửi kèm các dòng trò chơi tải khu vực** từ nhật ký của chính trò chơi, để một Sanctum bị nhận sai có thể được đối chiếu với những gì trò chơi đã tải.
- **Quyền điều khiển trở lại ngay khi aLogs ghi nhận xong màn hình:** trong Trộm Trứng, Liên Kết và Mô Phỏng Chiến Đấu Holo, aLogs chỉ giữ quyền điều khiển cho đến khi đọc màn hình và giữ lại ảnh chụp màn hình; việc gửi diễn ra ở chế độ nền. Trên màn hình Hạng của Trộm Trứng, quyền điều khiển trở lại sau tối đa 15 giây, và màn hình vẫn được đọc và gửi.
- **Mọi thứ aLogs hiển thị giờ đều bằng ngôn ngữ của bạn,** kể cả tin nhắn từ máy chủ AniiLogs (đăng nhập, ảnh hồ sơ, Báo cáo sự cố, dòng bảng xếp hạng trên Bảng điều khiển), nhãn bản đồ, la bàn và tên phím của Sanctum Helper, mô tả plug-in và hộp chọn ngôn ngữ của trình cài đặt.
- **Cập nhật theo bản cập nhật game ngày 11/12 (build 4168523):** các boss được đổi tên (Alpha Thunderstorm Turbo, Alpha Jartillary) và các tên mới mà game thêm vào đều được nhận biết ở cả 13 ngôn ngữ, nên đồng hồ đo và bảng xếp hạng hiển thị đúng như trong game.

### Sửa lỗi
- **Trình xem bố cục của Sanctum Helper hiện mọi bố cục khi đã đóng game:** khi Aniimo không chạy, bố cục nào cũng hiện ảnh lỗi.
- **Máy chủ Châu Âu: Sanctum Helper nhận ra các lượt Trộm Trứng của bạn.** Máy chủ Châu Âu đặt tên máy chủ trò chơi khác với Châu Mỹ và Châu Á - Thái Bình Dương, nên aLogs chưa bao giờ biết bạn đang ở trong trận tại đó.
- **Liên kết nhân vật hoạt động kể cả khi aLogs khởi động trước khi bạn đăng nhập game,** và ứng dụng cho biết khi đang đọc Hồ sơ của bạn.
- **Trận Trộm Trứng gửi lại clip:** từ bản cập nhật game ngày 11/12, một số đồng hồ đo không gửi clip kèm trận Trộm Trứng.
- **Plug-in: "Kiểm tra ngay" lại có thể nhấp sau lần kiểm tra đầu tiên.**
- **Cập nhật plug-in khi game đang chạy với quyền quản trị viên không còn làm nó hỏng cho đến khi khởi động lại** (Sanctum Helper bị mất bản đồ).
- **Mô Phỏng: mở rương phần thưởng cạnh cổng thoát không còn giữ thao tác của bạn trong 8 giây.**
- **Mô Phỏng: màn hình Gizmo lại đọc đủ mọi gizmo kể từ Mùa 2** (trước đó chỉ đọc được một phần).
- **Mô Phỏng: tay cầm của bạn không còn tác động vào game khi aLogs đang đọc màn hình Gizmo.**
- **Lượt Interlink lại có ảnh màn hình Đội Hình** (màn hình Đội Hình có tiêu đề mới từ Mùa 2).
- **Mô Phỏng: Gizmo Lõi đã nâng cấp (Final) lại được tính là 3 lượt chọn,** nên mọi gizmo đều được đọc.

## 0.1.39

### Mới
- **Số lần dùng kỹ năng hỗ trợ được đếm:** aLogs đếm số lần bạn dùng Kỹ Năng Cốt Lõi của ba Aniimo hỗ trợ và Tuyệt Kỹ của bạn trong một trận Liên Kết, rồi gửi các số đếm cùng với lượt chơi.
- **Mở thư mục Player.log:** một nút trên Bảng điều khiển để mở thư mục chứa nhật ký riêng của trò chơi.
- **Ping của bạn, trong Cài đặt chung › Mạng:** aLogs đo ping của bạn đến máy chủ trò chơi vài giây một lần khi thẻ này đang mở, và cho biết trò chơi mất bao lâu để kết nối đến máy chủ riêng của từng khu vực (thế giới chung, thế giới của riêng bạn, hầm ngục).
- **Ping của bạn trên trò chơi (Mạng › Hiện ping của tôi trên trò chơi, bật theo mặc định):** ở góc dưới bên trái, hiển thị giống cách trò chơi hiển thị UID của bạn ở góc dưới bên phải. Thẻ Mạng cũng cho biết khu vực máy chủ và các máy chủ đang được ping.

### Cải thiện
- **Lượt Mô Phỏng Chiến Đấu Holo cho biết mỗi Aniimo ở dạng nào,** đọc từ thẻ của nó trên màn hình Chiến Thắng.
- **Chỉ các lượt chơi mới được đưa lên bảng xếp hạng Liên Kết:** điểm cao nhất của bạn từ menu trò chơi được giữ trong nhật ký điểm của riêng bạn, và chỉ được gửi khi trang web tính điểm từ menu cho tài khoản của bạn.
- **Nhẹ hơn cho PC của bạn trong trận Trộm Trứng:** khi không có màn hình nào đang mở, aLogs chỉ nhìn phần trên của hình ảnh trò chơi, nơi thanh máu trùm và tiêu đề của màn hình kết thúc hiện ra, và đọc tiêu đề đó vài lần mỗi giây. Trước đây nó sao chép cả cửa sổ mỗi lần nhìn và đọc mọi ô chữ mỗi lần. Màn hình kết thúc vẫn được giữ lại ngay khi hiện ra, rồi được đọc và gửi đi.
- **Sanctum Helper nhẹ hơn cho PC của bạn trong lượt Trộm Trứng:** nó nhìn bản đồ nhỏ 30 lần mỗi giây (trước đây 60) và vẽ bản đồ của mình tối đa 30 lần mỗi giây (trước đây 60), và việc xác định vị trí của bạn chỉ mất từ một phần tư đến hơn một nửa một chút so với thời gian trước đây, tùy theo bản đồ (vẫn khoảng 15 lần mỗi giây). Mũi tên, hình nón tầm nhìn và bản đồ di chuyển theo từng bước 1/30 giây.
- **Đã bỏ tùy chọn Hiệu năng "Vẽ lại bản đồ góc khi bạn di chuyển":** nó không thay đổi gì cả, cả hai lựa chọn của nó đều vẽ bản đồ theo cùng một cách.
- **Trộm Trứng: Bảng điều khiển ghi trận mà bạn đã thoát ra được là "extracted",** đúng như cách gọi của trò chơi (Rút Lui Thành Công); trước đây ghi là "escaped".

### Sửa lỗi
- **Ưu Đãi Đặc Biệt của trưởng nhóm được đọc ngay cả khi các nhân vật phía sau màn hình Đội Hình đang cử động,** và được đọc lại sau khi các vị trí thay đổi.
- **Chiến Lợi Phẩm Trộm Trứng từ một triệu trở lên được đọc đúng (tối đa 999,999,999):** Chiến Lợi Phẩm bảy chữ số từng bị cắt mất chữ số cuối, nên trận được gửi đi mà không có Chiến Lợi Phẩm và không hiện trên bảng Chiến Lợi Phẩm.
- **Mô Phỏng Chiến Đấu Holo: MVP không bao giờ bị bỏ sót khỏi đội nữa,** ngay cả khi một Aniimo khác trông rất giống nó: thẻ MVP được so khớp với đội hình từ màn hình Chi Tiết Huấn Luyện.
