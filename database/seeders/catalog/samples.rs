use super::{SampleChapter, SampleStory};

const DOI_THUONG: (&str, &str) = ("Đời thường", "doi-thuong");
const PHIEU_LUU: (&str, &str) = ("Phiêu lưu", "phieu-luu");
const KY_AO: (&str, &str) = ("Kỳ ảo", "ky-ao");
const BI_AN: (&str, &str) = ("Bí ẩn", "bi-an");
const TAN_VAN: (&str, &str) = ("Tản văn", "tan-van");

pub(super) const STORIES: &[SampleStory] = &[
    SampleStory {
        title: "Mùa Quýt Qua Hiên",
        slug: "mua-quyt-qua-hien",
        author: "Mai Hiên",
        description: "Ngày trở về căn nhà cũ, An tìm thấy một giỏ quýt và cuốn sổ ghi những lời hẹn chưa thành. Cô quyết định đi tìm từng người có tên trong sổ.",
        genres: &[DOI_THUONG, TAN_VAN],
        published: true,
        completed: false,
        chapters: &[
            SampleChapter {
                title: "Chiếc giỏ bên cửa",
                body: "An về tới nhà khi nắng vừa chạm bậc thềm. Trên chiếc ghế tre cạnh cửa là một giỏ quýt, bên dưới lót tờ báo đã ngả màu. Cô nhận ra nút thắt lá buộc ở quai giỏ: bà vẫn buộc như thế mỗi lần gửi quýt cho hàng xóm.\n\nTrong giỏ có một cuốn sổ mỏng. Ở trang đầu, bà chỉ ghi một dòng: “Khi nào về, gửi một quả cho người vẫn bật đèn ở đầu ngõ.”",
                published: true,
            },
            SampleChapter {
                title: "Lời hẹn chưa gửi",
                body: "An chép lại các địa chỉ, chừa một khoảng trắng sau mỗi cái tên. Cô muốn dùng khoảng ấy để ghi những điều chưa kịp hỏi.",
                published: false,
            },
            SampleChapter {
                title: "Ngọn đèn đầu ngõ",
                body: "Chủ căn nhà đầu ngõ đang vá một chiếc lồng đèn. Thấy quả quýt trên tay An, ông dừng lại và kéo chiếc ghế trống ra dưới mái hiên.\n\n“Bà cháu dặn ông giữ hộ một chuyện,” ông nói. “Ngồi đi, trời còn lâu mới tối.”",
                published: true,
            },
        ],
    },
    SampleStory {
        title: "Con Tàu Qua Đồi Sương",
        slug: "con-tau-qua-doi-suong",
        author: "Hải Lâm",
        description: "Một người soát vé đi chuyến cuối qua đồi sương, nơi mỗi hành khách mang theo một địa danh đã biến mất khỏi bản đồ.",
        genres: &[PHIEU_LUU, BI_AN],
        published: true,
        completed: true,
        chapters: &[
            SampleChapter {
                title: "Tấm vé một chiều",
                body: "Khi con tàu rời ga, Quân đếm được bảy người trên toa cuối. Tấm vé nào cũng ghi một điểm đến khác nhau, nhưng giờ đến đều là ba giờ mười hai. Anh gấp tấm bản đồ lại, đợi một người lên tiếng trước.",
                published: true,
            },
            SampleChapter {
                title: "Ga ở bên kia sương",
                body: "Chuông reo ba tiếng. Những hành khách lần lượt bước xuống và gọi tên các ngôi làng cũ. Quân nhìn lại tấm biển trống trên sân ga, lấy bút viết vào đó cái tên cuối cùng. Lần đầu tiên sau nhiều năm, chuyến tàu trở về đúng giờ.",
                published: true,
            },
        ],
    },
    SampleStory {
        title: "Thư Viện Mở Cửa Lúc Mưa",
        slug: "thu-vien-mo-cua-luc-mua",
        author: "Vân Sậy",
        description: "Một thư viện chỉ xuất hiện trong cơn mưa cho phép khách mượn một cuốn sách kể về ngày mai của chính họ.",
        genres: &[KY_AO, BI_AN],
        published: true,
        completed: false,
        chapters: &[
            SampleChapter {
                title: "Cuốn sách chưa có chữ",
                body: "Thu bước vào để tránh mưa. Người thủ thư đặt lên bàn một cuốn sách bìa xanh, gáy sách còn thơm mùi hồ. Những trang đầu trắng tinh, trừ một dòng nhỏ: “Hãy mang ô khi trở về.”",
                published: true,
            },
            SampleChapter {
                title: "Bạn đọc trả muộn",
                body: "Người đàn ông đứng dưới ô cửa kể rằng ông đã giữ một cuốn sách suốt mười năm. Khi trả lại, ông thấy trên bìa có một cái tên khác. Đó là tên cô bé vừa chạy ngang qua quầy.",
                published: true,
            },
        ],
    },
    SampleStory {
        title: "Bếp Nhỏ Mùa Gió",
        slug: "bep-nho-mua-gio",
        author: "Mai Hiên",
        description: "Những mẩu chuyện về một căn bếp nhìn ra phố, nơi các bữa cơm thường bắt đầu bằng một lời mời hàng xóm.",
        genres: &[DOI_THUONG],
        published: true,
        completed: true,
        chapters: &[
            SampleChapter {
                title: "Nồi canh thứ hai",
                body: "Mẹ lấy thêm một cái bát dù nhà chỉ có hai người. Bà bảo cứ múc sẵn, ông thợ khóa cuối phố hôm nay về muộn. Đến khi gió lay cửa bếp, có tiếng gõ nhẹ và một bó rau thơm được đặt xuống thềm.",
                published: true,
            },
            SampleChapter {
                title: "Bữa cơm ngoài hiên",
                body: "Chúng tôi bưng mâm ra hiên khi mất điện. Hàng xóm mang sang một cây nến và mấy chiếc ghế đẩu. Bữa tối hôm đó ai cũng nghe được tiếng nói của người ngồi xa nhất.",
                published: true,
            },
        ],
    },
    SampleStory {
        title: "Những Trang Viết Bên Sông",
        slug: "nhung-trang-viet-ben-song",
        author: "Hải Lâm",
        description: "Ghi chép về những buổi sáng ven sông. Các chương đang được chuẩn bị.",
        genres: &[TAN_VAN],
        published: true,
        completed: false,
        chapters: &[],
    },
    SampleStory {
        title: "Nhà Ga Sau Cánh Cửa",
        slug: "nha-ga-sau-canh-cua",
        author: "Vân Sậy",
        description: "Bản thảo về một nhà ga nằm sau cửa căn hộ tầng bốn.",
        genres: &[KY_AO, PHIEU_LUU],
        published: false,
        completed: false,
        chapters: &[SampleChapter {
            title: "Tiếng còi tầng bốn",
            body: "Linh đặt tay lên chốt cửa thì có tiếng còi tàu vang lên. Cô rút tay lại, nghe một người ở phía bên kia hỏi có ai cần đổi chuyến không.",
            published: true,
        }],
    },
];
