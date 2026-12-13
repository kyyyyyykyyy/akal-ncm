<a id="top"></a>

<div align="center">

<!-- Header Banner Animasi -->
<a href="https://github.com/kyyyyyykyyy/akal-ncm">
  <img
    src="https://capsule-render.vercel.app/api?type=waving&color=0:090d16,35:0f172a,70:0369a1,100:38bdf8&height=240&section=header&text=AKAL-NCM&fontSize=72&fontColor=f0f9ff&fontAlignY=38&desc=Adaptive%20Next%20Concept%20Model&descSize=19&descColor=bae6fd&descAlignY=60&animation=fadeIn"
    width="100%"
    alt="AKAL-NCM — Adaptive Next Concept Model"
  />
</a>

<!-- Sub-header Typing Animation -->
<a href="https://github.com/kyyyyyykyyy/akal-ncm">
  <img
    src="https://readme-typing-svg.demolab.com?font=JetBrains+Mono&weight=500&size=16&duration=3400&pause=1000&color=38BDF8&center=true&vCenter=true&multiline=true&repeat=true&width=820&height=70&lines=Pelajari+konsep+berikutnya%2C+bukan+sekadar+pelajaran+berikutnya.;Mesin+pembelajaran+adaptif+dan+graf+pengetahuan+berbasis+Rust.;Sadar+retensi+memori+%C2%B7+Aliran+data+berbatas+%C2%B7+Berorientasi+CPU."
    alt="AKAL-NCM Tagline"
  />
</a>

<br />

<!-- Badges Ringkas & Bersih -->
<p>
  <img src="https://img.shields.io/badge/Rust-Edition%202021-0f172a?style=flat-square&logo=rust&logoColor=38bdf8" alt="Rust Edition 2021" />
  <img src="https://img.shields.io/badge/Runtime-Tokio-0f172a?style=flat-square&logo=rust&logoColor=7dd3fc" alt="Tokio Runtime" />
  <img src="https://img.shields.io/badge/Graph-Petgraph-0f172a?style=flat-square&logoColor=38bdf8" alt="Petgraph" />
  <img src="https://img.shields.io/badge/Architecture-Local--First%20%7C%20CPU--First-0369a1?style=flat-square" alt="Local-First CPU-First" />
</p>

<p>
  <a href="#ringkasan">Ringkasan</a> &nbsp;&middot;&nbsp;
  <a href="#arsitektur">Arsitektur</a> &nbsp;&middot;&nbsp;
  <a href="#susunan-workspace">Workspace</a> &nbsp;&middot;&nbsp;
  <a href="#model-pembelajaran">Model</a> &nbsp;&middot;&nbsp;
  <a href="#mulai-menggunakan">Mulai</a> &nbsp;&middot;&nbsp;
  <a href="#keamanan-dan-privasi">Keamanan</a> &nbsp;&middot;&nbsp;
  <a href="#peta-jalan">Peta Jalan</a>
</p>

</div>

---

<details>
<summary><strong>Daftar Isi Lengkap</strong></summary>

- [Ringkasan](#ringkasan)
- [Mengapa AKAL-NCM?](#mengapa-akal-ncm)
- [Prinsip Perancangan](#prinsip-perancangan)
- [Rangkaian Fitur](#rangkaian-fitur)
- [Arsitektur](#arsitektur)
- [Susunan Workspace](#susunan-workspace)
- [Model Pembelajaran](#model-pembelajaran)
- [Aliran Data dan Pengelolaan Memori](#aliran-data-dan-pengelolaan-memori)
- [Teknologi yang Digunakan](#teknologi-yang-digunakan)
- [Persyaratan](#persyaratan)
- [Mulai Menggunakan](#mulai-menggunakan)
- [Konfigurasi](#konfigurasi)
- [Menjalankan Aplikasi](#menjalankan-aplikasi)
- [Pengujian dan Pemeriksaan Kualitas](#pengujian-dan-pemeriksaan-kualitas)
- [Pemantauan dan Telemetri](#pemantauan-dan-telemetri)
- [Keamanan dan Privasi](#keamanan-dan-privasi)
- [Kinerja dan Pengujian Tolok Ukur](#kinerja-dan-pengujian-tolok-ukur)
- [Keterbatasan Saat Ini](#keterbatasan-saat-ini)
- [Peta Jalan](#peta-jalan)
- [Panduan Kontribusi](#panduan-kontribusi)
- [Daftar Pemeriksaan Rilis](#daftar-pemeriksaan-rilis)
- [Lisensi](#lisensi)
- [Ucapan Terima Kasih](#ucapan-terima-kasih)

</details>

---

<a id="ringkasan"></a>
## Ringkasan

**AKAL-NCM (Adaptive Next Concept Model)** adalah mesin pembelajaran adaptif berbasis Rust yang dirancang untuk memperkirakan penguasaan konsep oleh pelajar, memodelkan penurunan daya ingat terhadap waktu, dan merekomendasikan aktivitas belajar berikutnya secara relevan.

Sistem pembelajaran konvensional umumnya menyajikan urutan materi yang seragam bagi semua pengguna. AKAL-NCM mengambil pendekatan berbeda: materi dimodelkan sebagai graf pengetahuan, kondisi belajar diperkirakan dari catatan interaksi, lalu kebijakan rekomendasi memilih konsep berikutnya berdasarkan kondisi tersebut.

Proyek ini dibangun di atas empat pilar utama:

1. **Graf Konsep (*Concept Graph*)** — Konsep beserta hubungan prasyarat dan keterkaitannya direpresentasikan sebagai graf berarah.
2. **Perkiraan Penguasaan (*Mastery Estimation*)** — Riwayat interaksi pelajar digunakan untuk memperkirakan probabilitas penguasaan suatu konsep.
3. **Pemodelan Retensi (*Retention Modeling*)** — Jeda waktu dan tingkat kesulitan konsep menjadi masukan untuk memperkirakan peluang materi masih diingat.
4. **Pengarahan Adaptif (*Adaptive Routing*)** — Kebijakan rekomendasi memberi peringkat pada konsep kandidat dan menentukan langkah belajar selanjutnya.

Tujuan rancangan ini adalah menghadirkan mesin yang ringkas dengan prioritas pemrosesan lokal (*local-first*) untuk mendukung pembelajaran adaptif, demonstrasi pendidikan, modul literasi digital, serta jalur pelatihan terstruktur bagi pelaku usaha kecil.

> [!NOTE]
> **Batasan Penggunaan:** AKAL-NCM adalah sistem pendukung pembelajaran dan pemberi rekomendasi. Skor yang dihasilkan merupakan perkiraan model, bukan pengukuran mutlak atas kecerdasan, kemampuan, daya ingat, ataupun kinerja seseorang di masa depan. Setiap rekomendasi harus tetap dapat dijelaskan dan dapat diubah oleh pelajar maupun pengajar.

### Gambaran Singkat Proyek

| Atribut | Keterangan |
| :--- | :--- |
| **Nama Proyek** | AKAL-NCM — Adaptive Next Concept Model |
| **Bahasa Utama** | Rust (Edition 2021) |
| **Runtime Utama** | Tokio Asynchronous Runtime |
| **Representasi Graf** | Petgraph |
| **Pertukaran Data** | JSON / Serde |
| **Antarmuka Pengguna** | HTML5, CSS3, Vanilla JavaScript |
| **Visualisasi** | HTML5 Canvas |
| **Sasaran Runtime** | Pemrosesan lokal berorientasi CPU (*CPU-first*) |
| **Pendekatan Dataset** | Pemrosesan dalam memori tanpa menyimpan berkas mentah ke disk |
| **Alamat Lokal Bawaan** | `http://127.0.0.1:8080` |

> [!IMPORTANT]
> **Catatan Teknis & Verifikasi Sebelum Rilis:**
> - Ukuran batch `512` baris tidak otomatis menjamin penggunaan RAM selalu di bawah batas tertentu; ukuran tiap catatan, buffer dekompresi, alokasi parser, konkurensi, dan tensor model tetap memengaruhi puncak memori.
> - Istilah *tanpa penyimpanan dataset mentah* hanya berlaku untuk berkas dataset mentah; *checkpoint* model tetap dapat ditulis terpisah ke `checkpoints/`.
> - Persamaan retensi pada versi dasar menggunakan peluruhan eksponensial dan belum merupakan proses Hawkes penuh berbasis riwayat peristiwa.
> - Nilai target penguasaan (misalnya `0.75`) adalah parameter heuristik yang dapat dikonfigurasi, bukan ambang universal kondisi *flow state*.
> - Klaim kinerja spesifik (seperti batas RAM atau *frame rate*) hanya dipublikasikan apabila didukung tolok ukur yang dapat diulang.

---

<a id="mengapa-akal-ncm"></a>
## Mengapa AKAL-NCM?

Kurikulum statis menjadi tidak efisien ketika pelajar memulai dari tingkat pengetahuan yang berbeda, belajar dengan ritme masing-masing, atau melupakan materi pada rentang waktu yang bervariasi.

| Tantangan | Pendekatan AKAL-NCM | Manfaat yang Diharapkan |
| :--- | :--- | :--- |
| Urutan materi seragam untuk semua orang | Graf konsep dan pengarahan adaptif | Rekomendasi langkah belajar lebih relevan |
| Tingkat penguasaan sulit diukur | Perkiraan penguasaan dari riwayat interaksi | Gambaran kondisi belajar lebih informatif |
| Pengetahuan memudar seiring waktu | Perkiraan retensi berbasis jeda waktu | Saran pengulangan pada waktu yang tepat |
| Dataset besar membebani perangkat lokal | Pembacaan bertahap dengan batas ukuran | Konsumsi sumber daya lebih terkendali |
| Kebutuhan penerapan terlalu berat | Arsitektur Rust berorientasi CPU | Jejak penerapan lokal lebih ringkas |
| Alasan rekomendasi sulit ditelusuri | Komponen skor dan telemetri terbuka | Pemeriksaan dan *debugging* lebih mudah |

AKAL-NCM tidak dimaksudkan untuk menggantikan peran pengajar, melainkan menyediakan lapisan rekomendasi yang terukur bagi pelajar, guru, mentor, dan perancang materi.

---

<a id="prinsip-perancangan"></a>
## Prinsip Perancangan

1. **Mengutamakan Penggunaan Lokal (*Local-First*)**
   Aplikasi dirancang berjalan di perangkat pengguna dengan antarmuka HTTP pada alamat *loopback*. Pendekatan lokal mengurangi pengiriman data keluar, namun pengikatan server, akses peramban, log, kredensial, dan *checkpoint* tetap dikendalikan secara ketat.
2. **Penggunaan Sumber Daya Terbatas**
   Jalur pemasukan data menerapkan batas dalam satuan **byte**, bukan sekadar jumlah baris, karena 512 baris pendek memiliki jejak memori yang jauh berbeda dari 512 baris berukuran besar.
3. **Rekomendasi yang Dapat Dijelaskan**
   Setiap saran konsep dapat ditelusuri ke sinyal yang jelas: perkiraan penguasaan, perkiraan retensi, status prasyarat, serta keputusan eksplorasi kebijakan.
4. **Arsitektur Modular**
   Workspace memisahkan tipe inti, pemasukan data, graf konsep, mesin model, pengarah rekomendasi, dan server CLI agar tiap subsistem mudah diuji atau diganti secara independen.
5. **Pengukuran yang Jujur**
   Seluruh klaim kinerja harus berasal dari pengujian yang dapat diulang dengan spesifikasi perangkat keras, OS, profil build, dataset, dan metode ukur yang tercatat.
6. **Kendali Tetap di Tangan Manusia**
   Rekomendasi bersifat saran. Pelajar dan pengajar selalu dapat meninjau, melewati, mengulang, atau mengganti konsep yang dipilih sistem.

---

<a id="rangkaian-fitur"></a>
## Rangkaian Fitur

Daftar kemampuan inti yang menjadi sasaran arsitektur AKAL-NCM beserta cakupan pengujiannya:

| Kemampuan | Tujuan | Fokus Pengujian |
| :--- | :--- | :--- |
| **Graf Pengetahuan Konsep** | Menyimpan hubungan dan prasyarat antarkonsep | Pembentukan graf dan penelusuran simpul |
| **Model Peristiwa Pelajar** | Mewakili jawaban, percobaan, dan stempel waktu | Validasi masukan dan serialisasi |
| **Perkiraan Penguasaan** | Memperkirakan penguasaan pada tiap konsep | Kalibrasi probabilitas dan fungsi *loss* |
| **Perkiraan Retensi** | Memperkirakan peluang mengingat setelah jeda waktu | Sifat monoton dan konsistensi satuan waktu |
| **Komponen Model Graf** | Menggunakan konsep tetangga sebagai konteks | Dimensi tensor, gradien, dan stabilitas numerik |
| **Pengarah Adaptif** | Memberi peringkat pada konsep kandidat | Pengujian kebijakan dan kondisi tepi |
| **Pemasukan Data Kaggle** | Membaca dataset publik yang diizinkan | Autentikasi, aliran data, batas ukuran, parser |
| **Server HTTP Lokal** | Menyediakan API dan layanan aplikasi | Rute, validasi masukan, dan uji keamanan |
| **Antarmuka Web Ringan** | Menampilkan materi dan aktivitas diagnostik | Aksesibilitas dan kompatibilitas peramban |
| **Telemetri Canvas** | Menggambar metrik pelatihan dan pembelajaran | Stabilitas *rendering* dan kinerja tampilan |

### Kelompok Pengguna Sasaran

- **Pelajar** — Mendapatkan rekomendasi konsep berikutnya atau jadwal pengulangan yang sesuai.
- **Pendidik & Mentor** — Memantau sinyal kemajuan dan menyesuaikan jalur pembelajaran.
- **Mahasiswa & Peneliti** — Bereksperimen dengan model penguasaan berbasis graf dan peluruhan retensi.
- **Komunitas Usaha Kecil** — Menyusun jalur literasi digital atau pelatihan operasional dengan materi yang terkurasi.

---

<a id="arsitektur"></a>
## Arsitektur

AKAL-NCM disusun sebagai *workspace* Rust berisi enam *crate* dan satu antarmuka web ringan.

```mermaid
flowchart TD
    A[Dataset Publik / Interaksi Pelajar] --> B[ncm-kaggle-stream]
    B --> C[Batch dengan Batas Ukuran]
    C --> D[ncm-core-types]
    D --> E[ncm-concept-graph]
    E --> F[ncm-neural-engine]
    F --> G[ncm-bandit-router]
    G --> H[ncm-cli-server]
    H <--> I[HTML / CSS / Vanilla JS]
    I --> J[Telemetri HTML5 Canvas]
    H --> K[Penyimpanan Checkpoint]
    H --> L[API HTTP Lokal]
```

### Alur Permintaan dan Pembelajaran

1. Lapisan pemasukan data mengambil dataset yang diizinkan atau menerima peristiwa interaksi pelajar.
2. Masukan divalidasi lalu dipetakan ke tipe peristiwa dan *batch* inti.
3. Lapisan graf mengambil identitas konsep serta konteks relasi prasyaratnya.
4. Mesin model memperbarui perkiraan penguasaan konsep.
5. Komponen retensi memperkirakan urgensi pengulangan berdasarkan waktu yang berlalu.
6. Kebijakan pengarahan memberi peringkat pada konsep yang memenuhi syarat dan menghasilkan rekomendasi beserta komponen skornya.
7. Server mengirimkan respons JSON terstruktur ke antarmuka peramban.
8. Antarmuka menampilkan umpan balik, aktivitas berikutnya, dan telemetri.

```mermaid
sequenceDiagram
    participant U as Pelajar
    participant W as Antarmuka Web
    participant S as Server Rust
    participant G as Graf Konsep
    participant M as Mesin Model
    participant R as Pengarah Adaptif

    U->>W: Mengirim jawaban
    W->>S: Mengirim peristiwa belajar tervalidasi
    S->>G: Mencari konsep dan prasyarat
    G-->>S: Mengembalikan konteks graf
    S->>M: Memperbarui sinyal penguasaan & retensi
    M-->>S: Mengembalikan perkiraan kondisi pelajar
    S->>R: Memberi peringkat konsep kandidat
    R-->>S: Mengembalikan rekomendasi konsep berikutnya
    S-->>W: Respons JSON
    W-->>U: Menampilkan umpan balik & langkah selanjutnya
```

### Tanggung Jawab Setiap Crate

| Crate | Tanggung Jawab Utama | Batas Tanggung Jawab |
| :--- | :--- | :--- |
| `ncm-core-types` | Struktur data bersama dan tipe domain | Bebas dari logika server maupun antarmuka |
| `ncm-kaggle-stream` | Autentikasi dan pemasukan dataset | Menerapkan batas unduh, dekompresi, dan memori |
| `ncm-concept-graph` | Graf konsep berarah dan penelusuran | Memvalidasi ID konsep dan konsistensi graf |
| `ncm-neural-engine` | Operasi model dan perhitungan belajar | Menguji dimensi tensor, gradien, dan stabilitas numerik |
| `ncm-bandit-router` | Penilaian kandidat dan kebijakan eksplorasi | Menjamin keputusan dapat diperiksa dan direproduksi |
| `ncm-cli-server` | Orkestrasi aplikasi dan rute HTTP | Memvalidasi permintaan dan tidak membocorkan galat internal |

---

<a id="susunan-workspace"></a>
## Susunan Workspace

Struktur direktori proyek disusun secara modular agar setiap lapisan terisolasi dengan jelas:

```text
akal-ncm/
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── .gitignore
├── README.md
├── LICENSE                               # Lisensi resmi proyek
├── SECURITY.md                           # Kebijakan pelaporan kerentanan
│
├── configs/
│   ├── concepts.json                     # Deskripsi konsep dan kuis diagnostik terkurasi
│   └── engine.toml                       # Parameter model dan konfigurasi runtime
│
├── checkpoints/                          # Penyimpanan checkpoint model (diabaikan Git)
│
├── crates/
│   ├── ncm-core-types/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs
│   │
│   ├── ncm-kaggle-stream/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── auth.rs
│   │       └── streamer.rs
│   │
│   ├── ncm-concept-graph/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       └── graph.rs
│   │
│   ├── ncm-neural-engine/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── gat.rs
│   │       └── hawkes.rs
│   │
│   ├── ncm-bandit-router/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       └── policy.rs
│   │
│   └── ncm-cli-server/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           └── routes.rs
│
└── web-client/
    ├── index.html
    ├── style.css
    └── app.js
```

### Kebijakan Dependensi Workspace

- Kelola versi dependensi bersama secara terpusat melalui `[workspace.dependencies]` pada `Cargo.toml` root.
- Pertahankan `Cargo.lock` di repositori agar resolusi dependensi *build* selalu konsisten.
- Utamakan *crate* yang aktif dirawat dan tinjau catatan keamanan sebelum menaikkan versi.
- Hindari menambah dependensi eksternal jika tugas dapat diselesaikan dengan aman memakai pustaka standar atau *crate* yang sudah ada.
- Dokumentasikan alasan penambahan dependensi baru beserta kebutuhan *build native*-nya (jika ada).

---

<a id="model-pembelajaran"></a>
## Model Pembelajaran

Bagian ini merangkum rumusan matematis acuan yang menjadi landasan komponen estimasi penguasaan, konteks graf, retensi, dan pengarahan adaptif.

### 1. Perkiraan Penguasaan Konsep

Misalkan $c$ adalah identitas konsep, $x_c$ adalah vektor fitur pelajar dan konsep, serta $\hat{p}_c$ adalah perkiraan peluang penguasaan konsep tersebut:

$$\hat{p}_c = \sigma\bigl(f_\theta(x_c)\bigr)$$

dengan $f_\theta$ sebagai fungsi model dan $\sigma$ sebagai fungsi sigmoid logistik:

$$\sigma(z) = \frac{1}{1 + e^{-z}}$$

Untuk keluaran diagnostik biner, pelatihan menggunakan fungsi objektif *Binary Cross-Entropy*:

$$\mathcal{L}_{BCE} = -\frac{1}{N} \sum_{i=1}^{N} \Bigl[ y_i \log(\hat{p}_i) + (1 - y_i)\log(1 - \hat{p}_i) \Bigr]$$

Implementasi perlu menyertakan pembatasan rentang probabilitas (*clamping*), pemeriksaan nilai hingga (*finite-value check*), serta pengujian pada nilai logit ekstrem demi stabilitas numerik.

### 2. Konteks Berbasis Graf (*Graph Attention*)

Lapisan *graph attention* memberi bobot berbeda pada setiap konsep tetangga dibandingkan agregasi seragam:

$$e_{ij} = \operatorname{LeakyReLU}\!\left( \mathbf{a}^{T} [\mathbf{W} h_i \Vert \mathbf{W} h_j] \right)$$

$$\alpha_{ij} = \operatorname{softmax}_{j \in \mathcal{N}(i)}(e_{ij})$$

$$h'_i = \phi\!\left( \sum_{j \in \mathcal{N}(i)} \alpha_{ij} \mathbf{W} h_j \right)$$

Keterangan: $h_i$ adalah representasi simpul, $\mathcal{N}(i)$ himpunan tetangganya, $\mathbf{W}$ matriks transformasi terlatih, $\mathbf{a}$ vektor perhatian, dan $\phi$ fungsi aktivasi. Dokumentasi pada `ncm-neural-engine` perlu merinci dimensi tensor, jumlah *attention head*, normalisasi, *dropout*, dan metode agregasi yang dipakai.

### 3. Model Dasar Retensi Bergantung Waktu

Perkiraan retensi dasar menggunakan model peluruhan eksponensial:

$$R_c(\Delta t) = \exp\!\Bigl[ -(\lambda_0 + \alpha d_c)\Delta t \Bigr]$$

| Simbol | Keterangan |
| :--- | :--- |
| $R_c(\Delta t)$ | Perkiraan peluang retensi untuk konsep $c$ |
| $\Delta t$ | Waktu yang telah berlalu (gunakan satuan jam secara konsisten) |
| $\lambda_0$ | Laju peluruhan dasar ($\lambda_0 \ge 0$) |
| $\alpha$ | Sensitivitas terhadap tingkat kesulitan ($\alpha \ge 0$) |
| $d_c \in [0, 1]$ | Nilai kesulitan konsep yang telah dinormalisasi |

Untuk parameter non-negatif, sifat yang terpenuhi meliputi: $R_c(0) = 1$, nilai retensi selalu berada dalam $(0, 1]$, retensi tidak meningkat saat $\Delta t$ bertambah, dan konsep yang lebih sulit meluruh lebih cepat ketika $\alpha > 0$.

> [!NOTE]
> **Kejelasan Istilah:** Persamaan di atas adalah model peluruhan eksponensial dasar. Proses Hawkes penuh memerlukan fungsi intensitas pemicu diri (*self-exciting*) yang bergantung pada riwayat peristiwa. Gunakan istilah *model dasar retensi eksponensial* atau *eksperimen retensi terinspirasi Hawkes* sampai formulasi Hawkes penuh diimplementasikan dan divalidasi.

### 4. Tujuan Pemilihan Konsep Berikutnya

Kebijakan pengarahan mencari konsep yang penguasaannya mendekati target sekaligus meningkatkan prioritas pengulangan ketika retensi menurun:

$$\operatorname{Score}(c) = -\bigl\vert{}\hat{p}_c - p_{\text{target}}\bigr\vert{} + \beta\bigl(1 - R_c(\Delta t)\bigr)$$

$$c^* = \underset{c \in C_{\text{eligible}}}{\operatorname{argmax}} \; \operatorname{Score}(c)$$

- $\hat{p}_c$: perkiraan penguasaan konsep.
- $p_{\text{target}}$: target penguasaan yang dikonfigurasi (misalnya `0.75`).
- $R_c(\Delta t)$: perkiraan retensi saat ini.
- $\beta \ge 0$: bobot urgensi pengulangan.

Suku positif $+\beta(1 - R_c(\Delta t))$ memastikan konsep dengan retensi rendah memperoleh kenaikan skor saat sistem memilih nilai maksimum ($\operatorname{argmax}$).

### 5. Eksplorasi dan Eksploitasi

Jika pengarah dioperasikan sebagai *contextual bandit*, sistem membutuhkan fungsi imbalan (*reward*) yang eksplisit dan terbatas nilainya untuk menyeimbangkan:

- **Eksploitasi (*Exploitation*)** — Merekomendasikan konsep yang diperkirakan memberi kemajuan belajar paling efektif saat ini.
- **Eksplorasi (*Exploration*)** — Mengumpulkan sinyal terhadap konsep kandidat yang ketidakpastiannya masih tinggi.

Pendekatan kebijakan yang relevan mencakup *epsilon-greedy*, *Upper Confidence Bound (UCB)*, atau *Thompson sampling*. Desain *reward* perlu menghindari insentif pada perilaku dangkal (seperti menebak acak berulang kali) dengan mempertimbangkan ketepatan, durasi pengerjaan, retensi lanjutan, umpan balik pelajar, serta tingkat kesulitan tanpa menyimpulkan atribut pribadi yang sensitif.

---

<a id="aliran-data-dan-pengelolaan-memori"></a>
## Aliran Data dan Pengelolaan Memori

Pemasukan data dirancang untuk memproses dataset dalam *batch* berbatas ukuran tanpa menuliskan berkas dataset mentah ke disk lokal.

```mermaid
flowchart LR
    A[Endpoint HTTPS Kaggle] --> B[Permintaan Terautentikasi]
    B --> C[Aliran Jaringan Berbatas]
    C --> D[Validasi Arsip / CSV]
    D --> E[Batch Catatan Berbatas]
    E --> F[Konversi Fitur]
    F --> G[Langkah Pelatihan / Pembaruan]
    G --> H[Lepaskan Buffer Batch]
    G --> I[Checkpoint Model Opsional]
```

> [!TIP]
> **Tanpa Berkas Mentah ≠ Tanpa Disk:** Mengalirkan dataset tanpa menyimpannya ke disk tidak berarti seluruh aplikasi bebas operasi disk apabila *checkpoint*, konfigurasi, atau log tetap ditulis ke penyimpanan lokal.

### Kendali Memori yang Diterapkan

| Kendali | Alasan Penting |
| :--- | :--- |
| **Batas byte unduhan maksimum** | Mencegah respons jaringan dengan ukuran tak terduga |
| **Batas byte hasil dekompresi** | Melindungi sistem dari pembengkakan ukuran arsip (*zip bomb*) |
| **Batas jumlah entri arsip** | Menolak arsip dengan struktur entri tidak wajar |
| **Pengaman rasio kompresi** | Mendeteksi anomali isi arsip ZIP mencurigakan |
| **Batas byte per catatan CSV** | Mencegah alokasi memori tanpa batas pada satu baris |
| **Anggaran byte per batch** | Menjaga batas memori meski panjang tiap baris bervariasi |
| **Batas unduhan serentak** | Mencegah lonjakan penggunaan RAM gabungan |
| **Batas waktu & pembatalan** | Mencegah tugas macet menahan alokasi buffer |
| **Pelepasan buffer eksplisit** | Memastikan siklus hidup memori tetap terprediksi |
| **Tolok ukur puncak memori** | Memverifikasi penggunaan RAM nyata, bukan asumsi |

### Tata Kelola Dataset

Sebelum menggunakan dataset publik:
1. Catat pemilik, *slug* dataset, versi, URL sumber, dan tanggal pengambilan.
2. Tinjau lisensi serta ketentuan penggunaan dataset.
3. Pastikan pelatihan model dan penggunaan turunannya diizinkan.
4. Validasi nama berkas, skema kolom, *encoding*, dan batas ukuran.
5. Hindari pengumpulan data pribadi atau sensitif tanpa dasar hukum dan desain privasi yang jelas.
6. Jangan pernah memasukkan dataset unduhan maupun kredensial API ke repositori Git.

---

<a id="teknologi-yang-digunakan"></a>
## Teknologi yang Digunakan

| Lapisan | Teknologi | Peran |
| :--- | :--- | :--- |
| **Bahasa Sistem** | Rust (Edition 2021) | Keamanan memori & kompilasi *executable native* |
| **Runtime Asinkron** | Tokio | Eksekusi tugas asinkron & server HTTP lokal |
| **Klien HTTP** | Reqwest + Rustls TLS | Permintaan HTTPS & aliran dataset |
| **Pengolahan Data** | `csv` dan `zip` | Pembacaan arsip dan tabel dataset |
| **Struktur Graf** | Petgraph | Representasi graf konsep berarah |
| **Mesin Numerik** | Operasi Tensor Rust Murni | *Embedding*, *attention*, *loss*, dan gradien |
| **Serialisasi** | Serde & Serde JSON | Konfigurasi & pertukaran muatan API |
| **Konfigurasi Env** | Dotenvy | Pemuatan variabel lingkungan lokal |
| **Backend** | Layanan HTTP berbasis Tokio | Orkestrasi API lokal |
| **Frontend** | HTML5, CSS3, Vanilla JS | Antarmuka peramban ringan tanpa *bundler* berat |
| **Visualisasi** | HTML5 Canvas | Grafik pelatihan dan telemetri belajar |

---

<a id="persyaratan"></a>
## Persyaratan

### Perangkat Lunak
- Toolchain **Rust** (dipasang melalui `rustup`) beserta **Cargo**.
- **Git**.
- Peramban modern (Firefox, Chromium, Chrome, atau Edge).
- Toolchain *linker* C/C++ apabila dependensi pada platform target memerlukan kompilasi *native*.

> [!NOTE]
> Versi minimum usulan adalah **Rust 1.75+**. Selaraskan angka ini dengan versi yang benar-benar diverifikasi pada matriks CI dan `Cargo.toml`.

### Catatan Windows
Pada Windows dengan target **MSVC**, pasang *Visual Studio C++ Build Tools* beserta komponen MSVC terkait. Untuk target **GNU**, sesuaikan *linker* dengan *target triple* instalasi Rust yang digunakan.

### Akun Eksternal
Kredensial API Kaggle hanya diperlukan saat menjalankan jalur pemasukan dataset dari Kaggle. Pengembangan lokal untuk graf, model, server, dan antarmuka tetap diupayakan berjalan secara mandiri tanpa ketergantungan eksternal.

---

<a id="mulai-menggunakan"></a>
## Mulai Menggunakan

### 1. Salin Repositori

```bash
git clone [https://github.com/kyyyyyykyyy/akal-ncm.git](https://github.com/kyyyyyykyyy/akal-ncm.git)
cd akal-ncm
```

### 2. Siapkan Berkas Lingkungan Lokal

**Linux / macOS:**
```bash
cp .env.example .env
```

**Windows (PowerShell):**
```powershell
Copy-Item .env.example .env
```

Isi `.env` secara lokal sesuai format autentikasi yang digunakan oleh `ncm-kaggle-stream/src/auth.rs`:

```env
# Jangan pernah menaruh kredensial sungguhan ke README, kode sumber, atau riwayat Git.
KAGGLE_TOKEN=ganti_dengan_kredensial_lokal_anda
MAX_RAM_BUFFER_MB=256
```

### 3. Pastikan `.gitignore` Melindungi Berkas Lokal

```gitignore
# Rahasia lokal
.env
.env.*
!.env.example

# Artefak build Rust
/target/

# Status model yang dihasilkan dan dataset lokal
/checkpoints/*
!/checkpoints/.gitkeep
/data/
*.ckpt
*.checkpoint
*.bin

# Log lokal dan berkas editor
*.log
.DS_Store
.vscode/
.idea/
```

### 4. Bangun Workspace

```bash
cargo build --workspace
```

Untuk perangkat dengan sumber daya terbatas, batasi kompilasi paralel:

```bash
cargo build --workspace -j 4
```

### 5. Jalankan Pengujian

```bash
cargo test --workspace
```

### 6. Jalankan Server Lokal

```bash
cargo run -p ncm-cli-server
```

Periksa opsi baris perintah yang tersedia dengan:

```bash
cargo run -p ncm-cli-server -- --help
```

### 7. Buka Antarmuka Web

Setelah server aktif, buka di peramban:

```text
[http://127.0.0.1:8080](http://127.0.0.1:8080)
```

---

<a id="konfigurasi"></a>
## Konfigurasi

| Variabel / Berkas | Tujuan | Penanganan yang Disarankan |
| :--- | :--- | :--- |
| `KAGGLE_TOKEN` | Kredensial API Kaggle | Rahasia; jangan dicatat di log atau dikomit |
| `MAX_RAM_BUFFER_MB` | Anggaran memori aliran data | Validasi sebagai bilangan bulat positif (konversi ke byte) |
| `configs/engine.toml` | Parameter model & runtime | Validasi rentang nilai dan tolak masukan tidak sah |
| `configs/concepts.json` | Materi konsep & kuis | Validasi skema, ID unik, dan referensi prasyarat |
| `checkpoints/` | Status model tersimpan | Batasi izin akses dan validasi integritas saat memuat |

### Contoh `.env.example`

```env
KAGGLE_TOKEN=
MAX_RAM_BUFFER_MB=256
```

### Contoh `configs/engine.toml`

```toml
# Contoh konfigurasi mesin — sesuaikan nama kunci dengan loader pada implementasi.
embedding_dim = 32
learning_rate = 0.001
batch_size = 512
max_ram_buffer_mb = 256
mastery_target = 0.75
retention_beta = 0.20
```

Seluruh parameter numerik perlu divalidasi saat startup untuk menolak `NaN`, `Infinity`, ukuran buffer negatif, maupun dimensi tensor yang tidak cocok.

---

<a id="menjalankan-aplikasi"></a>
## Menjalankan Aplikasi

Urutan verifikasi operasional setelah konfigurasi selesai:

1. Pastikan seluruh dependensi dapat diunduh dan dikompilasi tanpa galat.
2. Jalankan `cargo test --workspace`.
3. Jalankan `cargo run -p ncm-cli-server` dari terminal lokal.
4. Konfirmasi log bahwa server aktif pada alamat *loopback*.
5. Uji alur belajar menggunakan materi contoh lokal sebelum mengaktifkan pemasukan dataset eksternal.
6. Periksa log dan telemetri untuk memastikan tidak ada rahasia atau data pribadi yang terekspos.

> [!CAUTION]
> Jangan pernah menyalin token atau kata sandi langsung ke argumen terminal, karena argumen proses dapat terekam oleh sistem operasi maupun utilitas pemantauan proses.

---

<a id="pengujian-dan-pemeriksaan-kualitas"></a>
## Pengujian dan Pemeriksaan Kualitas

### Pemeriksaan Standar

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Format kode sebelum melakukan *commit*:

```bash
cargo fmt --all
```

### Cakupan Pengujian yang Disarankan

| Area | Kasus Pengujian |
| :--- | :--- |
| **Tipe Inti** | Serialisasi bolak-balik (*round-trip*), ID tidak valid, batas stempel waktu |
| **Autentikasi Kaggle** | Token kosong, token tidak valid, pesan galat tanpa membocorkan rahasia |
| **Aliran Data** | Respons kosong, ukuran melebihi batas, koneksi terputus, *timeout* |
| **Pemrosesan ZIP** | Arsip rusak, entri berlebih, dekompresi melampaui batas, jalur tidak aman |
| **Parsing CSV** | *Encoding* rusak, baris cacat, kolom sangat besar, kolom wajib hilang |
| **Graf Konsep** | Simpul tidak dikenal, deteksi siklus prasyarat, konsep terisolasi |
| **Mesin Neural** | Ketidakcocokan dimensi tensor, kestabilan *loss*, validitas gradien, *seed* deterministik |
| **Model Retensi** | Jeda waktu nol, sifat monoton saat waktu bertambah, batas kesulitan, konsistensi satuan |
| **Pengarah Bandit** | Kandidat kosong, skor seri, rasio eksplorasi, arah skor maksimum |
| **Rute HTTP** | JSON cacat, badan permintaan terlalu besar, rute 404, permintaan serentak |
| **Frontend** | Navigasi papan ketik, responsivitas layar, manipulasi DOM aman, *rendering* grafik |

### Validasi Model

Nilai *training loss* saja tidak cukup untuk mengukur kualitas pembelajaran. Evaluasi model perlu mencatat:
- Strategi pemisahan data latih, validasi, dan uji (*train/val/test split*).
- Pencegahan kebocoran data antarpelajar maupun antarwaktu (*temporal leakage*).
- Kalibrasi probabilitas penguasaan dibandingkan model dasar sederhana (*baseline*).
- Kualitas prediksi retensi terhadap jeda waktu nyata.
- Perilaku sistem pada pelajar baru (*cold start*) dan konsep yang belum pernah ditemui.

---

<a id="pemantauan-dan-telemetri"></a>
## Pemantauan dan Telemetri

| Metrik | Kegunaan |
| :--- | :--- |
| **Jumlah baris & byte batch** | Memantau volume masukan dan anggaran memori |
| **Byte unduhan & durasi** | Mendeteksi hambatan jaringan |
| **Byte dekompresi & durasi** | Mengukur biaya ekstraksi arsip |
| **Memori saat ini & puncak** | Memverifikasi batas RAM dan mendeteksi lonjakan |
| **Durasi per langkah pelatihan** | Menilai efisiensi eksekusi model di CPU |
| **Loss pelatihan & validasi** | Memantau konvergensi dan indikasi *overfitting* |
| **Kalibrasi prediksi penguasaan** | Menilai keandalan keluaran probabilitas |
| **Kurva retensi terhadap waktu** | Memeriksa perilaku peluruhan memori |
| **Komponen skor rekomendasi** | Menjelaskan alasan peringkat tiap konsep |
| **Latensi HTTP & rasio galat** | Memantau kesehatan server lokal |

### Prinsip Keamanan Telemetri
- Jangan menampilkan token API, *header* otorisasi, atau variabel rahasia pada dasbor maupun log.
- Hindari menampilkan nama, email, atau teks bebas milik pelajar secara bawaan; gunakan ID pseudonim atau metrik agregat.
- Cantumkan satuan serta zona waktu dengan jelas agar jeda retensi (jam vs detik) tidak tertukar.

---

<a id="keamanan-dan-privasi"></a>
## Keamanan dan Privasi

1. **Perlindungan Kredensial**
   - Pastikan `.env` diabaikan oleh Git dan `.env.example` hanya berisi nilai kosong atau contoh.
   - Jangan menanamkan kredensial pada kode Rust maupun JavaScript klien.
   - Samarkan *header* otorisasi di pesan galat serta log. Jika rahasia sempat masuk ke riwayat Git, segera cabut dan ganti kredensial tersebut.
2. **Isolasi Jaringan Lokal**
   - Ikat server pengembangan ke `127.0.0.1` secara bawaan.
   - Penerapan jarak jauh wajib dilengkapi autentikasi, TLS, pembatasan ukuran permintaan, *rate limiting*, kebijakan CORS ketat, dan *logging* aman.
3. **Validasi Seluruh Masukan**
   - Perlakukan dataset, permintaan HTTP, konfigurasi, dan berkas *checkpoint* sebagai masukan tidak tepercaya.
   - Hindari `panic!` pada kondisi masukan tidak valid; kembalikan galat umum ke klien dan simpan detail aman di log internal.
4. **Pengamanan Arsip & Parser**
   - Terapkan batas byte terkompresi, batas byte dekompresi, batas jumlah entri, penolakan *path traversal*, penolakan *symlink*, serta batas panjang kolom CSV meskipun pemrosesan dilakukan di memori.
5. **Keamanan Klien Peramban**
   - Gunakan `textContent` alih-alih `innerHTML` saat merender teks dari pelajar untuk mencegah XSS.
   - Hindari skrip pihak ketiga yang tidak diperlukan pada runtime aplikasi.
6. **Integritas Checkpoint**
   - Validasi versi format, ukuran berkas, dimensi tensor, dan *checksum* sebelum memuat *checkpoint*.
   - Gunakan penulisan atomik (*atomic write*) agar proses yang terputus tidak merusak *checkpoint* terakhir yang valid.
7. **Minimalisasi Data Pelajar**
   - Kumpulkan hanya data yang dibutuhkan fitur pembelajaran dan sediakan mekanisme jelas untuk mengatur ulang atau menghapus status belajar.
8. **Audit Dependensi**
   ```bash
   cargo audit
   cargo deny check
   ```
   Tambahkan `SECURITY.md` berisi jalur pelaporan kerentanan privat sebelum menerima laporan keamanan dari pihak eksternal.

---

<a id="kinerja-dan-pengujian-tolok-ukur"></a>
## Kinerja dan Pengujian Tolok Ukur

Setiap publikasi tolok ukur kinerja wajib mencantumkan lingkungan pengujian berikut:
- Model CPU, jumlah inti, kapasitas RAM, dan sistem operasi.
- Versi toolchain Rust, profil *build* (`--release`), serta opsi *compiler*.
- Nama, versi, lisensi, jumlah baris, dan total ukuran byte dataset.
- Batas baris dan batas byte tiap *batch*.
- Prosedur pemanasan (*warm-up*), jumlah pengulangan, median & latensi ekor (*p95/p99*), serta puncak *resident memory (RSS)*.

### Skenario Pengujian Tolok Ukur
1. Membaca berkas CSV valid berukuran kecil.
2. Mengalirkan dataset mendekati batas byte maksimum.
3. Memproses baris dengan kolom berukuran ekstrem.
4. Memutus koneksi aliran data di tengah proses.
5. Menjalankan beberapa *batch* berurutan sambil memantau puncak RSS.
6. Menjalankan inferensi pada beberapa skala ukuran graf.
7. Menjalankan langkah pelatihan pada beberapa variasi dimensi *embedding*.
8. Mengukur latensi server di bawah permintaan lokal serentak.
9. Menguji *rendering* Canvas dengan jumlah titik data yang terus bertambah.

---

<a id="keterbatasan-saat-ini"></a>
## Keterbatasan Saat Ini

| Area | Keterbatasan | Dampak Praktis |
| :--- | :--- | :--- |
| **Akselerasi GPU** | Belum tersedia jalur CUDA/GPU | Pelatihan berskala besar dibatasi kinerja CPU |
| **Penyimpanan Sesi** | Status sesi pelajar tersimpan di memori | Status hilang ketika server dimatikan |
| **Kurasi Materi** | Konsep dan kuis disusun manual lewat JSON | Mutu dan cakupan bergantung pada kurasi |
| **Evaluasi Publik** | Belum ada tolok ukur publik terverifikasi | Efektivitas belajar belum dibuktikan secara independen |
| **Autentikasi Kaggle** | Bergantung pada skema API eksternal | Alur konfigurasi dapat berubah mengikuti kebijakan Kaggle |
| **Penerapan** | Ditujukan untuk server HTTP lokal | Eksposur publik memerlukan pengerasan keamanan tambahan |
| **Model Retensi** | Masih menggunakan peluruhan eksponensial | Belum merupakan proses Hawkes penuh berbasis riwayat peristiwa |

---

<a id="peta-jalan"></a>
## Peta Jalan

### Fondasi Keandalan
- [ ] Memverifikasi dan mendokumentasikan alur autentikasi Kaggle yang aktif.
- [ ] Menerapkan batas byte terkompresi dan dekompresi yang ketat.
- [ ] Menerapkan anggaran byte per *batch* di samping batas jumlah baris.
- [ ] Menambahkan validasi skema masukan pada seluruh rute HTTP.
- [ ] Menambahkan pengujian deterministik untuk perhitungan inti model.
- [ ] Menambahkan alur CI untuk `cargo fmt`, `cargo test`, dan `cargo clippy`.
- [ ] Menambahkan `SECURITY.md` dan pemeriksaan dependensi rutin.

### Kualitas Model
- [ ] Mendokumentasikan arsitektur *Graph Attention Network* secara rinci.
- [ ] Memvalidasi gradien dan stabilitas numerik melalui uji selisih hingga (*finite-difference*).
- [ ] Mengalibrasi probabilitas penguasaan pada set uji terpisah.
- [ ] Membandingkan model retensi dengan *baseline* sederhana.
- [ ] Mendefinisikan fungsi *reward* bandit yang transparan dan terbatas.
- [ ] Mengevaluasi performa pada skenario *cold start*.
- [ ] Mengkaji implementasi retensi berbasis riwayat peristiwa (Hawkes penuh).

### Kemampuan Produk
- [ ] Menambahkan penyimpanan sesi persisten dengan desain privasi terdokumentasi.
- [ ] Menambahkan versi metadata *checkpoint* dan pemulihan aman.
- [ ] Menambahkan validasi impor/ekspor berkas materi konsep.
- [ ] Meningkatkan aksesibilitas papan ketik dan dukungan pembaca layar.
- [ ] Menambahkan kendali peninjauan pengajar dan *override* rekomendasi.
- [ ] Menambahkan dukungan multibahasa untuk materi dan antarmuka.

### Operasional & Rilis
- [ ] Menyiapkan alur *release build* yang dapat direproduksi.
- [ ] Menambahkan *structured logging* dengan penyamaran rahasia otomatis.
- [ ] Mendokumentasikan pencadangan dan pemulihan penyimpanan persisten.
- [ ] Menyusun panduan penerapan jarak jauh yang aman (TLS + autentikasi).
- [ ] Memublikasikan hasil tolok ukur memori dan latensi yang dapat diulang.

---

<a id="panduan-kontribusi"></a>
## Panduan Kontribusi

Kontribusi terbuka untuk peningkatan ketepatan model, keandalan sistem, aksesibilitas, dokumentasi, maupun pengujian.

1. Buka *issue* terlebih dahulu untuk mendiskusikan perubahan berskala besar.
2. Buat *branch* khusus dari *branch* utama.
3. Fokuskan setiap *pull request* pada satu perubahan logis.
4. Sertakan atau perbarui pengujian untuk setiap perubahan perilaku.
5. Pastikan seluruh pemeriksaan lokal lulus sebelum mengajukan PR:
   - [ ] Deskripsi dan ruang lingkup perubahan jelas.
   - [ ] Pengujian mencakup perilaku baru atau yang diubah.
   - [ ] `cargo fmt --all -- --check` lulus.
   - [ ] `cargo test --workspace` lulus.
   - [ ] `cargo clippy --workspace --all-targets -- -D warnings` lulus.
   - [ ] Tidak ada rahasia, data pribadi, atau dataset unduhan yang ikut dikomit.
   - [ ] Dokumentasi konfigurasi dan perilaku telah diperbarui.
   - [ ] Dampak keamanan serta batas memori telah dipertimbangkan.

---

<a id="daftar-pemeriksaan-rilis"></a>
## Daftar Pemeriksaan Sebelum Rilis Publik

<details>
<summary><strong>Buka daftar verifikasi pra-rilis</strong></summary>

- [ ] Seluruh fitur yang ditulis pada dokumentasi benar-benar tersedia di kode sumber.
- [ ] Versi dependensi dan versi minimum Rust sesuai dengan hasil uji *build*.
- [ ] `.env`, dataset mentah, log lokal, dan *checkpoint* privat tidak masuk ke Git.
- [ ] Tidak ada kredensial di kode sumber, frontend, log, maupun riwayat Git.
- [ ] Lisensi dan atribusi dataset Kaggle telah diverifikasi.
- [ ] Batas unduhan, dekompresi, catatan CSV, permintaan HTTP, dan konkurensi aktif.
- [ ] Server terikat ke alamat *loopback* secara bawaan.
- [ ] Panduan penerapan eksternal mencakup autentikasi dan TLS.
- [ ] Rumus retensi dan arah skor rekomendasi konsisten dengan kode sumber.
- [ ] Klaim kinerja didukung metode pengukuran yang dapat diulang.
- [ ] Seluruh pengujian, *formatting*, *lint*, dan audit dependensi lulus.
- [ ] Berkas `LICENSE` dan `SECURITY.md` sudah tersedia.

</details>

---

<a id="lisensi"></a>
## Lisensi

Belum ada lisensi yang ditetapkan pada repositori ini. Tambahkan berkas `LICENSE` yang sesuai dan perbarui bagian ini sebelum menerbitkan proyek sebagai perangkat lunak sumber terbuka. Pastikan ketentuan lisensi kompatibel dengan seluruh dataset dan aset yang digunakan.

---

<a id="ucapan-terima-kasih"></a>
## Ucapan Terima Kasih

AKAL-NCM dibangun dengan memanfaatkan ekosistem Rust serta referensi dari bidang graf pengetahuan, teknologi pendidikan, pemodelan memori, dan pembelajaran daring.

- [Rust Programming Language](https://www.rust-lang.org/)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Tokio](https://tokio.rs/)
- [Reqwest](https://docs.rs/reqwest/)
- [Petgraph](https://docs.rs/petgraph/)
- [Serde](https://serde.rs/)
- [Kaggle API Documentation](https://www.kaggle.com/docs/api)

---

<div align="center">

**Dirancang dan dikembangkan oleh [`kyyyyyykyyy`](https://github.com/kyyyyyykyyy)**
<br />
<sub>Sistem AI &middot; Rekayasa Perangkat Lunak Rust &middot; Sistem Pembelajaran Adaptif</sub>

<br /><br />

<a href="https://github.com/kyyyyyykyyy">
  <img src="https://img.shields.io/badge/GitHub-kyyyyyykyyy-0f172a?style=for-the-badge&logo=github&logoColor=38bdf8" alt="Profil GitHub kyyyyyykyyy" />
</a>

<br /><br />

<a href="#top">
  <img
    src="https://capsule-render.vercel.app/api?type=waving&color=0:38bdf8,45:0369a1,75:0f172a,100:090d16&height=120&section=footer&animation=fadeIn"
    width="100%"
    alt="AKAL-NCM Footer"
  />
</a>

<sub>Bangun dengan cermat. Terus belajar. Jaga sistem tetap transparan.</sub>

</div>