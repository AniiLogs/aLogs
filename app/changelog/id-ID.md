# aLogs — patch notes (Bahasa Indonesia)

## 0.1.40

### Baru
- **aLogs dalam bahasamu:** aplikasi, semua yang ditampilkannya di atas game, peta dan notifikasi Sanctum Helper, ikon tray, jendela pembaruan, installer, dan patch notes ini, dalam ke-13 bahasa game. **Gunakan bahasa game** (Pengaturan Umum › Umum, menyala secara default) mengikuti bahasa yang kamu pilih di Aniimo, dan ikut berubah saat kamu mengubahnya di sana. Matikan untuk memilih bahasa sendiri; jika kamu masuk, itu adalah bahasa akun AniiLogs-mu, sama dengan bahasa situs web, jadi mengubahnya di salah satu tempat akan mengubah keduanya. Nama-nama dari game memakai istilah game dalam bahasa itu.
- **Layar game dibaca dalam semua bahasa:** dengan Aniimo dalam salah satu dari 13 bahasanya, aLogs kini membaca layarnya (bilah bos, layar hasil, Data Pertempuran, Sim Tempur Holo, Curi Telur, Profil-mu) dalam bahasa itu, dengan kata-kata game sendiri, jadi run-mu tercatat dan terkirim apa pun bahasa yang kamu mainkan. Tidak perlu memasang apa pun: jika Windows tidak punya pengenalan teks untuk bahasa itu (Thai, atau Mandarin, Jepang, Korea, dan Rusia tanpa OCR Windows-nya), aLogs membacanya dengan pembaca teks bawaannya sendiri. Nama pemain kini juga dibaca dalam huruf Mandarin, Jepang, dan Thai.
- **Saat game berjalan sebagai administrator,** Dasbor dan halaman Sanctum Helper memberitahukannya: Windows lalu mencegah tombol tahan dan tombol kontroler Sanctum Helper serta tekanan otomatis aLogs menjangkau game. Jalankan game secara normal, atau tekan **Biarkan aLogs menjangkau game**: setelah satu permintaan admin Windows, meter dan Sanctum Helper berjalan sebagai administrator sampai game ditutup (jendela aLogs tidak pernah).
- **Pengaturan Umum › Akun:** akun AniiLogs-mu di satu tempat: masuk dan keluar, karakter yang tertaut, siapa yang bisa melihat profilmu (Publik, Kustom, atau Pribadi), nama yang dipakai situs untukmu, siapa yang bisa melihat Run-ku, bisa ditemukan lewat nama tampilan atau mesin pencari, dan Tampilkan status online-ku. Semuanya disimpan di akunmu, jadi Edit profil di situs dan aLogs selalu sama. (Sebelumnya di Papan Peringkat › Akun dan hanya di situs.)
- **Beta Menu › Formulas** (tester): pemeriksaan panduan rumus yang masih perlu diuji di game, satu kartu masing-masing: skill apa dari Aniimo mana yang memicu efeknya, apa yang perlu dicoba, serta kotak jawaban dan komentar. Jawaban semua orang langsung muncul, jadi kamu bisa melihat apa yang masih perlu diuji.
- **Plug-in buatan orang lain:** aLogs kini bisa memasang plug-in yang dibuat di luar aLogs, setelah diperiksa dan ditandatangani AniiLogs. Masing-masing punya tempat sendiri di bilah samping dengan sakelar dan halamannya sendiri, dan saat versi baru yang disetujui keluar, **Pembaruan tersedia** muncul di bawah namanya: satu klik memasangnya, tanpa memulai ulang aLogs. Pengaturan Umum › Plug-in mencantumkannya. Sanctum Helper yang pertama: pembaruannya, termasuk peta Sanctum baru, kini bisa datang sendiri, di antara pembaruan aLogs.
- **Mode pengembang, untuk pembuat plug-in:** mulai aLogs dengan `--dev-plugins` untuk juga menjalankan plug-in buatanmu yang belum ditandatangani dari `%LOCALAPPDATA%\aLogs\plugins-dev`. Sebuah spanduk menandakan mode ini aktif, dan tidak ada yang dikirim ke papan peringkat sampai aLogs dimulai secara normal lagi.
- **Sanctum Helper memperbarui dirinya sendiri:** kini berasal dari rilisnya sendiri (github.com/AniiLogs/SanctumHelper) dan berada di folder plug-in aLogs seperti plug-in lainnya. Saat AniiLogs menyetujui rilis baru, **Pembaruan tersedia** muncul di bawah namanya.
- **Mode pengembang menambahkan Pengaturan Umum › Plug-in:** dengan `--dev-plugins`, buka folder plug-in, dan matikan plug-in apa pun sepenuhnya (tanpa tempat di bilah samping, tidak ada apa pun di atas game) sampai kamu menyalakannya lagi.
- **Pasang sendiri plug-in yang disetujui:** Pengaturan Umum › Plug-in mencantumkan plug-in yang sudah disetujui AniiLogs. **Pasang** menambahkannya dengan satu klik; plug-in itu punya tempat sendiri di bilah samping dan diperbarui dengan cara yang sama. (Mode pengembang tetap menambahkan folder plug-in dan sakelar untuk mematikan plug-in sepenuhnya.)
- **Plug-in yang disetujui diperbarui begitu pembuatnya merilis:** AniiLogs menyetujui plug-in sekali, dan setiap rilis baru di repositorinya sendiri menampilkan **Pembaruan tersedia** di bawah namanya, diperiksa dengan sidik jari berkas dari GitHub. Versi yang ditarik AniiLogs berhenti berjalan sampai versi berikutnya.
- **Pembaruan plug-in muncul dalam sekitar 15 menit:** aLogs memeriksanya setiap 15 menit, juga saat diperkecil atau di baki, dan setiap kali kamu membuka Pengaturan Umum › Plug-in atau halaman sebuah plug-in.
- **Versi tiap plug-in sekilas:** tampil di bawah nama plug-in di bilah samping ("v1.0.2"). Saat ada pembaruan, pemberitahuan pembaruan menggantikannya.
- **Versi aLogs di samping namanya di bilah samping:** "v0.1.40", atau dengan nomor beta berwarna amber pada beta ("v0.1.40 B14").
- **Tentang › Periksa pembaruan juga memeriksa setiap plug-in,** jadi pembaruan plug-in muncul di bawah namanya bersamaan dengan pembaruan aLogs.
- **Aniimo Outings, plug-in baru, ikut bersama aLogs dan aktif:** plug-in ini membaca layar hadiah saat Aniimo-mu pulang dari perjalanan dan mengirim apa yang mereka bawa ke AniiLogs untuk tabel drop. Plug-in ini tidak punya tempat di bilah samping: kalau tidak mau, matikan di Pengaturan Umum › Plug-in; plug-in tetap mati.

### Peningkatan
- **Siap untuk pembaruan Season 2 Aniimo (10 Des):** meter dan papan peringkat mengenali bos baru dan yang berubah, minggu Interlink berlanjut hingga 18 Januari, dan Sanctum Helper punya peta untuk tata letak Sanctum yang baru.
- **Tips agar peta Sanctum langsung muncul:** jika Pengaturan › Tampilan › Penerangan Global Prakomputasi di game mati, halaman Sanctum Helper menyarankan untuk menyalakannya. Game lalu menyebut Sanctum yang dimuatnya, dan Sanctum Helper langsung menampilkan petanya tanpa menunggu mengenali minimap-mu.
- **Sanctum Helper membedakan Sanctum yang mirip dengan lebih aman:** saat dua tata letak tampak sama di minimap-mu, ia membandingkan bagian di mana peta keduanya berbeda, dan menunggu alih-alih menebak selama keduanya masih cocok dengan yang sudah kamu jelajahi.
- **Laporkan masalah mengirim baris-baris saat game memuat areanya** dari log game sendiri, agar Sanctum yang salah dikenali bisa dicek terhadap apa yang dimuat game.
- **Kendalimu kembali begitu aLogs selesai menangkap layar:** di Curi Telur, Interlink, dan Sim Tempur Holo, aLogs menahan kendalimu hanya sampai layar terbaca dan tangkapan layarnya disimpan; pengiriman berjalan di latar belakang. Di layar peringkat Curi Telur, kendali kembali paling lama 15 dtk, dan layar tetap dibaca dan dikirim.
- **Semua yang ditampilkan aLogs kini dalam bahasamu,** termasuk pesan dari server AniiLogs (masuk, foto profil, Laporkan masalah, baris papan peringkat di Dasbor), label peta, kompas, dan nama tombol Sanctum Helper, deskripsi plug-in, dan jendela bahasa penginstal.
- **Mengikuti pembaruan game 11 Des (build 4168523):** bos yang namanya berubah (Alpha Thunderstorm Turbo, Alpha Jartillary) dan nama baru yang ditambahkan game dikenali dalam ke-13 bahasa, jadi meter dan papan peringkat menampilkannya seperti di game.

### Perbaikan
- **Penjelajah tata letak Sanctum Helper menampilkan setiap tata letak saat game tertutup:** tanpa Aniimo berjalan, setiap tata letak tampil sebagai gambar rusak.
- **Server Eropa: Sanctum Helper melihat permainan Curi Telur-mu.** Server Eropa menamai server game-nya berbeda dari Amerika dan Asia-Pasifik, jadi aLogs tidak pernah tahu kamu sedang dalam pertandingan di sana.
- **Tautkan karakter berfungsi meski aLogs dimulai sebelum kamu masuk ke game,** dan aplikasi menunjukkan saat Profilmu sedang dibaca.
- **Permainan Curi Telur mengirim klipnya lagi:** sejak pembaruan game 11 Des, beberapa meter tidak mengirim klip bersama permainan Curi Telur.
- **Plug-in: "Periksa sekarang" bisa diklik lagi setelah pemeriksaan pertama.**
- **Memperbarui plug-in saat game berjalan sebagai administrator tidak lagi merusaknya sampai dimulai ulang** (Sanctum Helper kehilangan petanya).
- **Sim Tempur Holo: membuka peti hadiah di dekat gerbang keluar tidak lagi menahan input kamu selama 8 detik.**
- **Sim Tempur Holo: layar Gizmo kembali membaca setiap gizmo sejak Season 2** (sebelumnya hanya membaca sebagian).
- **Sim Tempur Holo: controller kamu tidak lagi sampai ke game saat aLogs membaca layar Gizmo.**
- **Run Interlink kembali membawa gambar Roster-nya** (layar Roster punya judul baru sejak Season 2).
- **Sim Tempur Holo: Gizmo Inti yang ditingkatkan (Final) kembali dihitung 3 pilihan,** jadi setiap gizmo terbaca.

## 0.1.39

### Baru
- **Penggunaan skill support-mu dihitung:** aLogs menghitung seberapa sering kamu memakai Skill Inti dari tiga Aniimo support-mu dan Ultimate-mu dalam pertarungan Interlink, lalu mengirim hitungannya bersama run.
- **Buka folder Player.log:** tombol di Dasbor yang membuka folder log milik game.
- **Ping-mu, di Pengaturan Umum › Jaringan:** aLogs mengukur ping-mu ke server game setiap beberapa detik selama tab itu terbuka, dan menunjukkan berapa lama game butuh untuk terhubung ke server masing-masing area (dunia bersama, duniamu sendiri, dungeon).
- **Ping-mu di game (Jaringan › Tampilkan ping-ku di game, menyala secara default):** di kiri bawah, digambar seperti cara game menggambar UID-mu di kanan bawah. Tab Jaringan juga menyebut region server dan server yang di-ping.

### Peningkatan
- **Run Sim Tempur Holo mencatat wujud setiap Aniimo,** dibaca dari kartunya di layar Menang.
- **Hanya run yang masuk ke papan peringkat Interlink:** skor terbaikmu dari menu game tetap ada di catatan skormu sendiri, dan hanya dikirim jika situs menghitung skor menu untuk akunmu.
- **Lebih ringan untuk PC-mu selama match Curi Telur:** saat tidak ada layar yang tampil, aLogs melihat bagian atas gambar game, tempat bar bos dan judul layar akhir muncul, dan membaca judul itu beberapa kali per detik. Sebelumnya ia menyalin seluruh jendela setiap kali melihat dan membaca semua kotak teks setiap kali. Layar akhir tetap ditahan begitu muncul, lalu dibaca dan dikirim.
- **Sanctum Helper lebih ringan untuk PC-mu dalam run Curi Telur:** ia melihat minimap 30 kali per detik (sebelumnya 60) dan menggambar petanya hingga 30 kali per detik (sebelumnya 60), dan menentukan posisimu kini butuh seperempat hingga sedikit di atas separuh waktu sebelumnya, tergantung petanya (tetap sekitar 15 kali per detik). Panah, kerucut pandang, dan peta bergerak dalam langkah 1/30 detik.
- **Opsi Performa "Gambar ulang peta sudut saat kamu bergerak" dihapus:** opsi ini tidak mengubah apa pun, kedua pilihannya menggambar peta dengan cara yang sama.
- **Curi Telur: Dasbor menyebut match yang berhasil kamu tinggalkan sebagai "extracted",** sesuai istilah game (Ekstraksi Berhasil); sebelumnya tertulis "escaped".

### Perbaikan
- **Penawaran Spesial milik pemimpin tetap terbaca meski karakter di belakang layar Roster bergerak,** dan dibaca ulang setelah posisi kursi berubah.
- **Rampas Curi Telur sejuta atau lebih kini terbaca (hingga 999,999,999):** Rampas tujuh digit terpotong di digit terakhirnya, sehingga match terkirim tanpa Rampas-nya dan tidak muncul di papan Rampas.
- **Sim Tempur Holo: MVP tidak pernah lagi tertinggal dari tim,** bahkan saat Aniimo lain sangat mirip dengannya: kartu MVP dicocokkan dengan tim dari layar Detail Latihan.
