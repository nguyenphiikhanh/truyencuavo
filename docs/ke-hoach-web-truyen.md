# Kế hoạch xây dựng web đọc truyện Vị Cam Quýt

## Mục tiêu và phạm vi

Độc giả có thể tìm truyện, mở chương và đọc trên điện thoại mà không cần tài khoản. Thành viên có thể theo dõi truyện và tiếp tục đọc trên thiết bị khác. Admin có thể biên tập, xem trước, xuất bản và gỡ nội dung trong khu quản trị.

Vị Cam Quýt phục vụ truyện chữ tiếng Việt miễn phí, với nội dung do đội vận hành có quyền đăng tải. Chương truyện có thể chứa ảnh minh họa do Admin chèn trong trình soạn thảo. Giao diện dùng nhận diện riêng. Trang chủ áp dụng các đặc điểm đã đối chiếu gồm điều hướng theo danh mục, tìm kiếm ngay phía trên nội dung và các kệ truyện có bìa. Tiếp tục đối chiếu luồng chi tiết truyện và màn đọc khi nghiệm thu. [Trang tham chiếu Ngủ Đùng Đùng](https://ngudungdung.men/)

**Điều kiện phát hành.** Hoàn thành và nghiệm thu toàn bộ chức năng User, Admin và các yêu cầu kỹ thuật trong tài liệu trước khi triển khai production. Các giai đoạn trong checklist là thứ tự thực hiện. Dùng staging để tích hợp và nghiệm thu trước khi phát hành.

## Chức năng User

| Nhóm | Chức năng |
| --- | --- |
| Khám phá | Trang chủ có truyện nổi bật do Admin chọn và truyện mới cập nhật. Tìm theo tên truyện hoặc tác giả, hỗ trợ tiếng Việt có dấu và không dấu. Lọc theo thể loại, trạng thái và phân trang. Bảng xếp hạng ngày/tuần, gợi ý truyện liên quan. |
| Chi tiết truyện | Xem ảnh bìa, tên, tác giả, giới thiệu, thể loại, trạng thái đang ra/hoàn thành, danh sách chương và nút đọc từ đầu hoặc đọc tiếp. Chia sẻ danh sách truyện yêu thích. |
| Đọc chương | Đọc không cần đăng nhập, chuyển chương trước/sau, chọn chương, đổi cỡ chữ, giãn dòng và nền sáng/tối. Lưu tùy chỉnh trên thiết bị. Thông báo có chương mới cho truyện đang theo dõi. |
| Tài khoản | Đăng ký bằng hai trường: username (6–20 ký tự) và password (8–16 ký tự). Đăng nhập bằng username và password, đăng xuất, đổi tên hiển thị và đổi mật khẩu khi đã đăng nhập. Khôi phục tài khoản. |
| Tủ truyện | Theo dõi hoặc bỏ theo dõi, xem truyện đã lưu, xem lịch sử đọc, tiếp tục từ chương đã đọc gần nhất. Đồng bộ theo tài khoản. Đồng bộ vị trí trong chương, sắp xếp tủ bằng bộ sưu tập cá nhân. |
| Phản hồi | Thành viên gửi báo lỗi nội dung ở trang truyện hoặc trang chương, kèm mô tả. Bình luận chương, có thể bôi đen đoạn văn để trích dẫn. Đánh giá truyện và báo cáo bình luận. |

## Chức năng Admin

| Nhóm | Chức năng |
| --- | --- |
| Tổng quan | Xem số truyện/chương theo trạng thái, nội dung mới cập nhật và báo lỗi đang chờ xử lý. Báo cáo xu hướng đọc theo thời gian. |
| Danh mục | Tạo, sửa và tìm tác giả, thể loại. Cảnh báo khi xóa mục đang được truyện sử dụng. Gộp tác giả hoặc thể loại trùng. |
| Truyện | Tạo, sửa, xem trước, xuất bản, gỡ xuất bản. Quản lý ảnh bìa, mô tả, slug, tác giả, thể loại và trạng thái đang ra/hoàn thành. Chỉnh sửa hàng loạt và lập lịch xuất bản truyện. |
| Chương | Tạo, sửa và chèn ảnh trực tiếp trong trình soạn thảo Tiptap. Xem trước, sắp thứ tự, xuất bản và gỡ xuất bản từng chương. Tìm chương theo tên hoặc số trong một truyện. Nhập nhiều chương từ tệp được cấp quyền, kiểm tra lỗi trước khi nhập, lập lịch xuất bản. |
| Trang chủ | Chọn, bỏ chọn và đổi thứ tự truyện nổi bật. Lên lịch các danh sách nổi bật. |
| Người dùng và quyền | Tìm tài khoản, khóa/mở khóa, quản lý vai trò Admin. Kiểm soát truy cập khu quản trị ở máy chủ và bảo vệ tài khoản Admin cuối cùng. Tách quyền biên tập, xuất bản, kiểm duyệt và quản trị người dùng. |
| Báo lỗi | Lọc báo lỗi, mở đúng truyện/chương, cập nhật trạng thái mới/đang xử lý/đã xử lý và ghi chú nội bộ. Phân công và thống kê thời gian xử lý. |
| Kiểm duyệt | Xem bình luận bị báo cáo, ẩn hoặc khôi phục bình luận, ghi nhận kết quả xử lý. |
| Nhật ký | Tra cứu người thực hiện, thời điểm và đối tượng của thao tác xuất bản, gỡ xuất bản, khóa tài khoản và thay đổi vai trò. Xuất báo cáo nhật ký. |

## Bình luận kèm trích dẫn

- Khi độc giả bôi đen văn bản trong nội dung chương, hiển thị nút **Bình luận đoạn này** gần vùng chọn trên desktop hoặc dưới dạng nút dễ chạm trên mobile. Giữ đoạn đã chọn khi người dùng bấm nút để mở ô soạn bình luận.
- Hiển thị bản xem trước trích dẫn trong ô soạn và cho phép bỏ trích dẫn trước khi gửi. Thành viên vẫn có thể bình luận trực tiếp ở cuối chương. Nếu khách chọn bình luận, yêu cầu đăng nhập và khôi phục đoạn đã chọn khi quay lại.
- Sau khi gửi, hiển thị trích dẫn thành khối riêng phía trên nội dung bình luận. Đoạn dài tối đa 200 ký tự hiển thị nguyên văn. Đoạn dài hơn lấy phần đầu và phần cuối, nối bằng ` .... `. Tính cả dấu chấm và khoảng trắng trong giới hạn 200 ký tự, đồng thời cắt theo ký tự hiển thị để giữ nguyên dấu tiếng Việt.
- Máy chủ xác nhận đoạn trích thuộc nội dung chương lúc gửi và lưu nội dung trích dưới dạng văn bản cùng bình luận. Nếu chương vừa được chỉnh sửa và đoạn trích không còn khớp, giữ nội dung người dùng đã nhập và cho phép chọn lại hoặc bỏ trích dẫn.

## Thiết kế kỹ thuật

Repo đang ở bộ khung Laravel for Rust 0.3.0, có đăng nhập phiên đã cấu hình ở tầng framework và trang Welcome tại route web gốc. MySQL là cơ sở dữ liệu của dự án. Giữ Inertia 3, React, TypeScript và Tailwind. Đăng ký route tại `src/routes/web.rs`, tổ chức handler theo tài nguyên trong `src/http/handlers/`, model trong `src/models/`, migration bổ sung trong `database/migrations/` và màn hình trong `resources/js/pages/`.

**Quy tắc migration.** Mọi thay đổi DDL trên MySQL đều phải có migration mới trong `database/migrations/`, kể cả thay đổi bảng, cột, kiểu dữ liệu, chỉ mục, ràng buộc và collation. Triển khai DDL qua migration ở mọi môi trường. Khi cần sửa schema đã áp dụng, tạo migration tiếp theo.

| Khu vực | Quyết định đề xuất |
| --- | --- |
| URL công khai | `/`, `/truyen`, `/truyen/{slug}`, `/truyen/{slug}/chuong/{chapter_slug}`. Danh sách lọc và tìm kiếm lưu trạng thái qua query string. |
| URL riêng | `/tai-khoan`, `/tu-truyen`, `/lich-su` yêu cầu đăng nhập. Route `/admin` yêu cầu quyền Admin, kiểm tra trên cả thao tác đọc và sửa. |
| Danh mục | `authors`, `genres`, `stories`, `genre_story`, `chapters`. Slug truyện duy nhất toàn site. Slug và thứ tự chương duy nhất trong mỗi truyện. Trạng thái hoàn thành truyện độc lập với trạng thái xuất bản. |
| Tài khoản | Điều chỉnh `users` để dùng username duy nhất làm định danh đăng nhập, lưu mật khẩu đã băm và hỗ trợ vai trò, trạng thái khóa. Kiểm tra độ dài username và password ở máy chủ. `story_follows` và `reading_progress` có ràng buộc duy nhất theo cặp user–truyện. Tiến độ lưu chương đã đọc gần nhất theo thời điểm, kể cả khi người dùng chủ động đọc lại chương trước. |
| Vận hành | `content_reports` lưu đối tượng được báo lỗi và trạng thái xử lý. `admin_audit_logs` lưu thao tác quản trị. Dùng giao dịch cho thay đổi quan trọng và bản ghi nhật ký tương ứng. |
| Hiển thị | Truyện và chương công khai dùng trạng thái nháp/đã xuất bản/đã gỡ. Chương chỉ công khai khi cả truyện và chương đều đã xuất bản. Áp dụng cùng điều kiện cho tìm kiếm, chương trước/sau và sitemap. Bản xem trước chỉ mở cho Admin. |
| Tìm kiếm và lưu trữ | Dùng MySQL với bộ ký tự `utf8mb4`. Kiểm thử tìm kiếm tiếng Việt có dấu và không dấu, gồm cả cặp đ/d, trước khi chốt collation và cách chuẩn hóa từ khóa. Đánh chỉ mục theo truy vấn danh sách và thứ tự chương. Lưu ảnh bìa qua lớp filesystem, kiểm tra loại và dung lượng tệp. Lọc nội dung định dạng của trình soạn thảo trước khi hiển thị. |

## Trình soạn thảo Admin và lưu ảnh

- Dùng **Tiptap bản mã nguồn mở (MIT)** với extension `Image`. Hộp thoại shadcn/ui có hai tab **Tải ảnh lên** và **Chọn ảnh có sẵn**. Tải danh sách ảnh từ API quản trị, tìm theo tên, phân trang và chèn ảnh đã chọn tại vị trí con trỏ. [Tài liệu Tiptap](https://tiptap.dev/docs/editor/getting-started/overview)
- Trình soạn thảo chương hỗ trợ định dạng văn bản và chèn ảnh từ máy, kèm văn bản thay thế. Hiển thị tiến độ theo từng ảnh, cho thử lại nếu lỗi và chỉ chèn ảnh vào nội dung sau khi tải thành công.
- Đề xuất Admin gửi tệp qua backend. Backend kiểm tra quyền, định dạng thực tế và kích thước tệp, sau đó upload bằng S3 `PutObject` lên MinIO. Lưu mã ảnh hoặc object key ổn định để mở lại bản nháp và tránh lưu URL ký có hạn vào nội dung chương.
- Đề xuất dùng bucket riêng tư. Trình duyệt tải ảnh qua URL của ứng dụng. Backend kiểm tra trạng thái công khai của truyện và chương hoặc quyền xem trước của Admin, rồi đọc và truyền ảnh từ MinIO qua S3 `GetObject`. Giữ thông tin xác thực S3 ở backend.
- Chạy MinIO trong Docker container với volume bền vững tại `/data`. Cấu hình endpoint, bucket và tài khoản dịch vụ S3 theo môi trường. Chuẩn bị kiểm tra kết nối và sao lưu object cùng dữ liệu MySQL. [Tài liệu MinIO trên Docker](https://github.com/minio/minio/blob/master/docs/docker/README.md)

## Thiết kế ưu tiên mobile

Áp dụng mobile-first cho mọi trang công khai, tài khoản và khu Admin. Thiết kế luồng chính trên màn hình hẹp trước, sau đó mở rộng bố cục khi có thêm không gian.

- **Trang chủ, danh sách và chi tiết truyện:** Bộ lọc mở trong Sheet, giữ lựa chọn khi đóng và mở lại. Ảnh bìa có kích thước phù hợp màn hình, nội dung chính và nút đọc nằm trong luồng cuộn tự nhiên.
- **Màn đọc và bình luận:** Chữ dễ đọc, tùy chỉnh cỡ chữ và giãn dòng, mục lục dễ mở bằng một tay. Thanh điều hướng tôn trọng vùng an toàn của thiết bị và chừa khoảng đệm để đọc được đoạn cuối. Nút bình luận khi bôi đen cần hoạt động cùng menu chọn văn bản của hệ điều hành.
- **Tài khoản và Admin:** Biểu mẫu ưu tiên một cột. Danh sách Admin gom thao tác theo từng mục để biên tập và xử lý báo lỗi trên màn hình hẹp. Kiểm tra thanh công cụ Tiptap, hộp thoại chọn ảnh và các nút xác nhận khi bàn phím ảo đang mở.
- **Tương tác và hiệu năng:** Nhắm vùng chạm tối thiểu 44 × 44 CSS px cho thao tác chính. Kiểm tra tăng cỡ chữ, màn hình ngang và chế độ giảm chuyển động. Giữ nội dung đang xem ổn định khi tải dữ liệu trên mạng chậm.

## Thư viện frontend và phản hồi khi tải

- **Tailwind CSS v4** cho layout responsive và biến CSS của màn đọc. Dùng chung token cho màu, khoảng cách và trạng thái tương tác. Màn đọc có nền sáng, tối, sepia và lưu tùy chỉnh cỡ chữ, giãn dòng theo thiết bị.
- **shadcn/ui với Radix UI** cho nút, trường nhập, menu, Skeleton, Sheet và Dialog. Dùng Sheet cho mục lục và tùy chỉnh đọc trên mobile, Dialog cho xác nhận gỡ truyện. **Lucide React** dùng cho biểu tượng điều hướng và thao tác.
- **CSS transitions** khoảng 120–200 ms cho nút, menu và hộp thoại. Thêm **Motion** khi cần hiệu ứng thanh công cụ đọc hoặc sắp lại danh sách. Hỗ trợ `prefers-reduced-motion` trong CSS và `reducedMotion="user"` nếu dùng Motion.
- **TanStack Table** bổ sung cho khu Admin khi cần chọn nhiều dòng hoặc sắp xếp nhiều cột. Bộ lọc và phân trang danh sách lớn xử lý ở máy chủ.

| Tình huống | Phản hồi khi tải và khi có lỗi |
| --- | --- |
| Điều hướng Inertia, chuyển chương | Báo đang tải ở nút được bấm và dùng thanh tiến trình Inertia cho điều hướng lâu. Giữ chương hiện tại đọc được trong khi chờ. Khi thành công, đưa người đọc về đầu chương mới. Khi lỗi mạng, giữ vị trí đọc và cho thử lại. |
| Danh sách tải lần đầu | Dùng Skeleton theo kích thước thẻ truyện, ảnh bìa hoặc hàng của bảng. Hiển thị trạng thái rỗng sau khi máy chủ trả về danh sách rỗng. |
| Tìm kiếm, lọc hoặc phân trang | Giữ kết quả hiện tại và báo đang cập nhật trong vùng danh sách. Debounce khi gõ tìm kiếm và chỉ hiển thị phản hồi của truy vấn mới nhất. Nếu lỗi, giữ bộ lọc và cho thử lại. |
| Gửi form hoặc gọi API thay đổi dữ liệu | Đổi nhãn nút theo thao tác, ví dụ “Đang lưu…”, và chặn gửi lặp khi đang xử lý. Giữ dữ liệu đã nhập nếu có lỗi, báo lỗi kiểm tra ngay tại trường và hiển thị xác nhận khi thao tác hoàn tất. |
| Yêu cầu dữ liệu cục bộ | Theo dõi trạng thái theo từng yêu cầu. Đặt `aria-busy` trên vùng liên quan, thông báo trạng thái bằng văn bản cho trình đọc màn hình và giữ các phần còn lại của trang dùng được. |

## Kế hoạch SEO

### Pha 1. Chuẩn bị trước khi phát hành

| Hạng mục | Triển khai |
| --- | --- |
| HTML cho trang công khai | Dùng Inertia SSR để HTML ban đầu có tiêu đề, mô tả truyện, nội dung chương và liên kết điều hướng. Kiểm tra bằng cách mở URL trực tiếp và đọc HTML trả về. Đặt `lang="vi"` và dùng heading theo cấu trúc nội dung. [Google về JavaScript SEO](https://developers.google.com/search/docs/crawling-indexing/javascript/javascript-seo-basics) |
| Metadata | Tạo title riêng cho trang truyện và chương, ví dụ `Chương 12 – Tên truyện \| Vị Cam Quýt`. Viết mô tả truyện riêng và dùng tên chương cùng tóm tắt ngắn nếu có. Thêm Open Graph cho chia sẻ với URL và ảnh bìa phù hợp. |
| URL chuẩn | Mỗi truyện, chương và trang phân trang đủ điều kiện index có canonical tuyệt đối trỏ về chính URL chuẩn của nó. Dùng 301 khi đổi slug hoặc chuẩn hóa host. Trả 404 cho URL không tồn tại và 404 hoặc 410 cho nội dung bị gỡ tùy chính sách. [Google về canonical](https://developers.google.com/search/docs/crawling-indexing/consolidate-duplicate-urls) |
| Chính sách index | Ưu tiên trang chủ, truyện và chương đã xuất bản, cùng trang thể loại có giới thiệu do Admin biên tập và ít nhất một truyện công khai. Đặt `noindex` cho kết quả tìm kiếm nội bộ và các tổ hợp bộ lọc không phục vụ tìm kiếm từ Google. Cho phép Google đọc chỉ thị `noindex` trên các URL này. Bảo vệ trang tài khoản, Admin, xem trước và staging bằng xác thực hoặc giới hạn truy cập. |
| Sitemap và liên kết | Tạo `/sitemap.xml` từ URL công khai, canonical, trả 200 và đủ điều kiện index. Dùng `lastmod` theo lần sửa nội dung có ý nghĩa. Cập nhật sitemap khi xuất bản, gỡ hoặc đổi slug và khai báo trong `robots.txt`. Mục lục, phân trang, chương trước/sau và breadcrumb dùng liên kết có `href` để trình thu thập có thể theo được. |
| Nội dung và dữ liệu có cấu trúc | Viết giới thiệu riêng cho từng truyện, chuẩn hóa tên tác giả/thể loại và dẫn tới chương đầu cùng mục lục. Thêm JSON-LD `BreadcrumbList` khớp với đường dẫn hiển thị trên trang truyện và chương. [Google về BreadcrumbList](https://developers.google.com/search/docs/appearance/structured-data/breadcrumb) |
| Hiệu năng mobile | Định kích thước ảnh bìa, dùng ảnh responsive, tải lười ảnh bên dưới màn hình đầu và ưu tiên ảnh chính nếu đó là phần tử LCP. Tách thư viện quản trị khỏi trang đọc. Mục tiêu ở phân vị 75 là LCP ≤ 2,5 giây, INP ≤ 200 ms và CLS ≤ 0,1. [Google về Core Web Vitals](https://developers.google.com/search/docs/appearance/core-web-vitals) |

### Pha 2. Phát hành và theo dõi

- Xác minh tên miền và gửi sitemap trong Google Search Console. Dùng URL Inspection cho trang chủ, một trang truyện, một chương và một trang thể loại. Kiểm tra HTML Google thấy, canonical và trạng thái index.
- Theo dõi URL đã lập chỉ mục, lỗi thu thập, trang trùng canonical, lượt hiển thị, lượt nhấp và CTR theo nhóm trang. Rà soát hằng tuần trong tháng đầu để ưu tiên sửa lỗi theo ảnh hưởng.
- Đo trang truyện và màn đọc trên mobile bằng PageSpeed Insights trước khi phát hành. Theo dõi Core Web Vitals từ dữ liệu thực khi có đủ mẫu.

## Checklist triển khai và nghiệm thu

### 1. Chốt phạm vi và thiết kế

- [ ] Đối chiếu trang tham chiếu khi truy cập được hoặc khi có ảnh chụp. Ghi lại các luồng và thành phần cần giữ trên desktop/mobile.
- [ ] Duyệt sitemap và wireframe cho trang chủ, danh sách, chi tiết truyện, màn đọc, tủ truyện và khu biên tập.
- [ ] Chốt cách xác minh chủ tài khoản khi khôi phục mật khẩu, với đăng ký chỉ gồm username và password.
- [ ] Chốt nguồn nội dung được phép đăng, quy tắc đặt số chương, xử lý chương ngoại truyện và chính sách đổi slug sau khi xuất bản.

### 2. Xây nền tảng

- [ ] Đồng bộ tính năng driver và cấu hình kết nối của Laravel for Rust với MySQL, rồi kiểm tra kết nối ở môi trường phát triển và kiểm thử.
- [ ] Tạo migration cho toàn bộ thay đổi DDL. Tạo quan hệ và factory cho các model cần dùng trong kiểm thử. Kiểm tra migration trên cả database mới và database đã chạy phiên bản trước.
- [x] Tạo seeder tiếng Việt cho tác giả, thể loại, truyện nhiều chương, chương nháp, truyện chưa công khai và truyện chưa có chương. Kiểm thử nạp hai lần và giữ lại chỉnh sửa đã lưu.
- [x] Đăng ký bằng username và password, đăng nhập bằng username và kiểm tra quyền Admin trên MySQL. Kiểm thử mốc username 6/20 ký tự, password 8/16 ký tự, giá trị ngoài giới hạn và username trùng.
- [x] Kiểm thử tài khoản bị khóa mất quyền truy cập. Phiên cũ vẫn hết hiệu lực sau khi mở khóa và thành viên có thể đăng nhập lại bằng phiên mới.
- [x] Dùng layout độc giả xuyên suốt khi chuyển menu. Hỗ trợ chế độ sáng/tối theo hệ điều hành hoặc lựa chọn đã lưu, với nền sepia riêng cho nội dung chương.
- [ ] Xây layout công khai và quản trị, màn lỗi, trạng thái tải/rỗng và phản hồi lỗi form. Tích hợp shadcn/ui, Lucide và token Tailwind cho giao diện công khai, màn đọc và Admin.

### 3. Quản trị và xuất bản

- [x] Tạo tác giả/thể loại, tạo và sửa truyện/chương chữ, quản lý thứ tự chương và kiểm tra quyền truy cập trực tiếp.
- [x] Tìm và sửa tác giả, thể loại trong Admin. Kiểm thử quyền sửa dữ liệu và giữ nguyên URL thể loại khi sửa tên hoặc giới thiệu.
- [ ] Hoàn thiện dashboard và luồng tải ảnh lên.
- [ ] Tích hợp Tiptap, hộp thoại tải/chọn ảnh và MinIO Docker. Kiểm tra chèn lại ảnh có sẵn trong thư viện. Kiểm thử upload S3, xem ảnh trong bản nháp, đọc ảnh sau xuất bản, kiểm tra quyền ảnh sau khi gỡ và xác nhận ảnh vẫn đọc được sau khi tạo lại container với cùng volume.
- [x] Admin đặt hoặc đổi lịch xuất bản truyện và chương theo giờ Việt Nam. Đã kiểm thử URL trực tiếp, danh mục và sitemap trước và đúng giờ hẹn, cùng luồng chuyển từ hẹn giờ sang công khai ngay và gỡ truyện.
- [x] Admin gộp tác giả và thể loại trùng. Đã kiểm thử phân quyền, chọn nhầm chính mục nguồn, chuyển truyện công khai và truyện nháp, và loại liên kết thể loại trùng. URL thể loại nguồn được gỡ khi gộp.
- [ ] Nghiệm thu chỉnh sửa truyện hàng loạt, nhập nhiều chương và báo lỗi từng dòng.
- [ ] Nghiệm thu quyền biên tập, xuất bản, kiểm duyệt và quản trị người dùng. Kiểm tra báo cáo xu hướng đọc và xuất nhật ký.
- [x] Quản lý báo lỗi trong Admin, có lọc trạng thái, phân công người xử lý, ghi chú nội bộ, liên kết đến truyện/chương và thống kê thời gian xử lý trung bình.
- [x] Kiểm thử HTTP luồng Admin tạo truyện → thêm chương nháp → xem trước nội dung đã lưu → xuất bản → gỡ xuất bản. Kiểm tra nội dung chưa công khai qua URL trực tiếp và danh mục công khai.
- [x] Admin tìm tài khoản, khóa/mở khóa và cấp/thu hồi quyền. Bảo vệ Admin đang hoạt động cuối cùng và từ chối yêu cầu quản lý từ thành viên thường.
- [x] Ghi và tra cứu nhật ký khóa/mở khóa, đổi quyền và xuất bản/gỡ truyện hoặc chương.
- [x] Admin tìm, chọn, bỏ chọn, đổi thứ tự và đặt lịch hiển thị truyện nổi bật theo giờ Việt Nam.

### 4. Danh mục và trải nghiệm đọc

- [x] Làm trang chủ với truyện mới cập nhật, danh sách truyện, tìm theo tên hoặc tác giả, lọc theo thể loại và trạng thái, phân trang giữ bộ lọc, chi tiết truyện và danh sách chương.
- [x] Hiển thị kệ truyện nổi bật trên trang chủ theo thứ tự đã đặt, tự ẩn khi hết lịch hoặc truyện được gỡ.
- [ ] Hoàn thiện ảnh bìa trên các màn hình công khai.
- [x] Xếp hạng hôm nay và 7 ngày theo số thành viên khác nhau mở chương, tính theo ngày Việt Nam. Gợi ý truyện cùng thể loại. Kiểm thử lọc nội dung công khai, lượt đọc lặp và thời điểm qua ngày.
- [x] Làm màn đọc chữ responsive, có cỡ chữ, giãn dòng, nền sáng/tối/sepia lưu trên thiết bị và điều hướng chương. Kiểm thử HTTP chương đầu/cuối, bỏ qua chương nháp và truyện chưa có chương.
- [ ] Nghiệm thu trên trình duyệt thao tác tùy chỉnh chữ/nền và chuyển chương khi chương xen giữa bị gỡ.
- [ ] Kiểm tra tìm tiếng Việt có dấu/không dấu, giữ bộ lọc khi phân trang và đọc chương dài trên màn hình nhỏ.

### 5. Tính năng thành viên

- [x] Xây tủ truyện, lịch sử và nút đọc tiếp. Khi chương trong lịch sử bị gỡ, dẫn người dùng về trang truyện để chọn chương còn công khai.
- [x] Xây form báo lỗi nội dung ở trang truyện và trang chương.
- [ ] Hoàn thiện khôi phục tài khoản, bộ sưu tập cá nhân, chia sẻ danh sách yêu thích, đồng bộ vị trí trong chương và thông báo chương mới cho truyện đang theo dõi. Kiểm tra quyền truy cập danh sách chia sẻ và xử lý thông báo trùng.
- [x] Kiểm thử theo dõi và cập nhật tiến độ lặp lại, tách dữ liệu giữa hai tài khoản và đọc tiếp trong lượt truy cập mới.
- [ ] Nghiệm thu đọc tiếp trên hai thiết bị thật.
- [x] Kiểm tra báo lỗi gửi từ chương xuất hiện trong Admin và cập nhật được trạng thái xử lý trên MySQL và Chrome mobile.

### 6. Bình luận, trích dẫn và kiểm duyệt

- [x] Hoàn thiện bình luận chương, đánh giá truyện, báo cáo bình luận và luồng Admin kiểm duyệt, ẩn hoặc khôi phục bình luận.
- [x] Kiểm tra trên Chrome ở 390 px và 1440 px luồng chọn đoạn, mở ô bình luận, giữ trích dẫn qua đăng nhập, đăng và bỏ trích dẫn. Kiểm thử HTTP bình luận thường.
- [ ] Nghiệm thu thao tác chọn nhiều đoạn, bỏ vùng chọn và tương tác cùng menu chọn chữ của hệ điều hành trên thiết bị thật.
- [x] Kiểm tra trích dẫn 199, 200, 201 và 230 ký tự, gồm tiếng Việt có dấu tổ hợp. Xác nhận phần hiển thị giữ cả đầu và cuối với tổng độ dài tối đa 200 ký tự.
- [x] Kiểm tra đăng nhập rồi quay lại cùng trích dẫn và từ chối đoạn trích khi chương thay đổi trước lúc gửi.
- [ ] Nghiệm thu trên trình duyệt vùng chọn nằm ngoài nội dung chương.

### 7. Nghiệm thu toàn bộ trên staging

- [x] Có HTTP feature tests cho xuất bản/gỡ, quyền Admin, tìm kiếm, điều hướng chương và tủ truyện. Đã chạy `cargo test` trên MySQL tạm, `cargo clippy --all-targets` và `cargo fmt --check`.
- [ ] Nghiệm thu các trang ở chiều rộng 320, 375 và 430 CSS px, rồi kiểm tra luồng chính trên Safari iOS và Chrome Android. Kiểm tra cuộn ngang ngoài ý muốn, bàn phím ảo, vùng chạm và vùng an toàn. Thử tìm truyện → đọc → chuyển chương, đăng nhập → đọc tiếp và Admin → soạn chương → chọn ảnh → lưu.
- [x] Chạy kiểm tra TypeScript, định dạng và lint toàn repo. Build tài nguyên trình duyệt và SSR.
- [ ] Kiểm tra tương phản, bàn phím và màn đọc trên desktop/mobile.
- [ ] Thử mạng chậm, mất kết nối và phản hồi về sai thứ tự khi tìm kiếm. Kiểm tra chuyển chương, thử lại sau lỗi, bấm gửi nhiều lần, giữ dữ liệu form và chế độ giảm chuyển động.
- [x] Triển khai và kiểm tra HTML SSR cục bộ cho trang chủ, danh mục, bảng xếp hạng, trang truyện và chương. Đã xác minh tiêu đề, mô tả, canonical, breadcrumb JSON-LD, `noindex` cho đăng nhập và bộ lọc, và HTTP 404 cho chương nháp.
- [x] Tạo `robots.txt` và sitemap index từ `APP_URL`, chia sitemap theo trang tĩnh, truyện và chương. Đã kiểm tra XML và loại trừ chương nháp hoặc chương thuộc truyện nháp trên MySQL tạm.
- [x] Triển khai trang đích thể loại `/the-loai/{slug}`, có thể biên tập giới thiệu trong Admin. Đã kiểm thử lọc truyện công khai, metadata và sitemap chỉ nhận thể loại có giới thiệu và truyện công khai.
- [ ] Bổ sung ảnh Open Graph cho truyện và chuyển hướng 301 cho slug cũ.
- [ ] Nghiệm thu SSR, phân trang, canonical, `noindex` và mã HTTP của chương đã gỡ trên staging. Kiểm tra breadcrumb bằng Rich Results Test.
- [ ] Kiểm thử xuất bản, gỡ và đổi slug trên staging để xác nhận sitemap cập nhật đúng.
- [ ] Trên staging, kiểm tra migration, khôi phục bản sao lưu MySQL và dữ liệu MinIO, cùng health check `/up`.
- [ ] Đối chiếu từng chức năng trong bảng User và Admin với kết quả nghiệm thu. Xử lý các mục chưa đạt rồi kiểm tra lại trước khi chốt bản phát hành.

### 8. Triển khai production

- [ ] Triển khai khi tất cả các mục nghiệm thu trước phát hành đã đạt. Kiểm tra cấu hình production, bản sao lưu và chạy migration của bản phát hành.
- [ ] Chạy lại các luồng chính trên production, gồm Admin đăng truyện có ảnh, khách đọc chương, thành viên đọc tiếp và bình luận kèm trích dẫn.
- [ ] Xác minh Search Console, gửi sitemap, kiểm tra mẫu URL công khai và bắt đầu theo dõi SEO.
