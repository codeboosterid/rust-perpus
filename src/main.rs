use std::io;

//Data buku tidak pernah berubah -> const
const JUMLAH: usize = 5;
// Cetakan (formulir) untuk satu buku
#[derive(Debug)]
struct Buku {
    judul: &'static str,
    penulis: &'static str,
    tahun: u16,
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum StatusBuku {
    Tersedia,
    Dipinjam { anggota: u16 },
}

impl StatusBuku {
    fn peminjam(&self) -> Option<u16> {
        match self {
            StatusBuku::Dipinjam { anggota } => Some(*anggota),
            StatusBuku::Tersedia => None,
        }
    }
    fn teks(&self) -> String {
        match self {
            StatusBuku::Tersedia => String::from("Tersedia"),
            StatusBuku::Dipinjam { anggota } => format!("Dipinjam oleh anggota #{anggota}"),
        }
    }
}

fn baca_anggota() -> u16 {
    println!("Nomor anggota:");
    let mut teks = String::new();
    io::stdin().read_line(&mut teks).expect("gagal membaca");
    teks.trim().parse().unwrap_or(0)
}

#[derive(Debug, Clone, Copy)]
struct IdBuku(usize);
const KATALOG: [Buku; JUMLAH] = [
    Buku::baru("Laskar Pelangi")
        .penulis("Andrea Hirata")
        .tahun(2005),
    Buku::baru("Bumi Manusia dan Hawan")
        .penulis("Pramoedya")
        .tahun(1980),
    Buku::baru("Ronggeng Dukuh Paruk")
        .penulis("Ahmad Tohari")
        .tahun(1982),
    Buku::baru("Negeri 5 Menara")
        .penulis("Ahmad Fuadi")
        .tahun(2009),
    Buku::baru("Cantik Itu Luka")
        .penulis("Eka Kurniawan")
        .tahun(2002),
];

impl Buku {
    const fn baru(judul: &'static str) -> Self {
        Self {
            judul,
            penulis: "Anonim",
            tahun: 0,
        }
    }

    const fn penulis(mut self, penulis: &'static str) -> Self {
        self.penulis = penulis;
        self
    }

    const fn tahun(mut self, tahun: u16) -> Self {
        self.tahun = tahun;
        self
    }
    fn info(&self) -> String {
        if self.tahun == 0 {
            format!("{} - {} (tahun ?)", self.judul, self.penulis)
        } else {
            format!("{} - {} ({})", self.judul, self.penulis, self.tahun)
        }
    }
}

impl IdBuku {
    fn indeks(self) -> Option<usize> {
        if self.0 == 0 || self.0 > JUMLAH {
            None
        } else {
            Some(self.0 - 1)
        }
    }
}

fn tampilkan(status: &[StatusBuku; JUMLAH]) {
    for i in 0..JUMLAH {
        let buku = &KATALOG[i];
        //match: cek saklar ada di posisi Manusia
        println!("{}. {} [{}]", i + 1, buku.info(), status[i].teks());
    } // ← penutup for
} // ← penutup fn

fn pinjam(status: &mut [StatusBuku; JUMLAH], id: IdBuku) {
    let Some(i) = id.indeks() else {
        println!("Nomor {} tidak ada.", id.0);
        return;
    };
    if status[i] != StatusBuku::Tersedia {
        println!("Maaf, \"{}\" sedang dipinjam.", KATALOG[i].judul);
    } else {
        let anggota = baca_anggota();
        if anggota == 0 {
            println!("Nomor anggota tidak valid.");
            return;
        }
        status[i] = StatusBuku::Dipinjam { anggota };
        println!("Berhasil meminjam \"{}\".", KATALOG[i].judul);
    }
}

fn kembalikan(status: &mut [StatusBuku; JUMLAH], id: IdBuku) {
    let Some(i) = id.indeks() else {
        println!("Nomor {} tidak ada.", id.0);
        return;
    };

    let Some(anggota) = status[i].peminjam() else {
        println!("\"{}\" tidak sedang dipinjam.", KATALOG[i].judul);
        return;
    };

    if baca_anggota() != anggota {
        println!("Maaf, hanya peminjam yang boleh mengembalikan.");
        return;
    }

    status[i] = StatusBuku::Tersedia;
    println!("Terima kasih, \"{}\" sudah kembali.", KATALOG[i].judul);
}

fn cek_peminjam(status: &[StatusBuku; JUMLAH], id: IdBuku) {
    let Some(i) = id.indeks() else {
        println!("Nomor {} tidak ada.", id.0);
        return;
    };
    if let Some(anggota) = status[i].peminjam() {
        println!(
            "\"{}\" sedang dipinjam anggota #{anggota}.",
            KATALOG[i].judul
        );
    } else {
        println!("\"{}\" ada di rak, silakan dipinjam.", KATALOG[i].judul);
    }
}

fn cari_judul(kata: &str) -> Option<IdBuku> {
    if kata.is_empty() {
        return None;
    }

    let kata = kata.to_lowercase();

    for (i, buku) in KATALOG.iter().enumerate() {
        if buku.judul.to_lowercase().contains(&kata) {
            return Some(IdBuku(i + 1));
        }
    }
    None
}

fn menu_cari(status: &[StatusBuku; JUMLAH]) {
    println!("Kata dalam judul:");
    let mut teks = String::new();
    io::stdin().read_line(&mut teks).expect("gagal membaca");

    // match: buka kotak Option, dua kemungkinan
    match cari_judul(teks.trim()) {
        Some(id) => cek_peminjam(status, id),
        None => println!("Buku tidak ditemukan."),
    }
}

fn baca_nomor() -> IdBuku {
    println!("Nomor buku (1-{JUMLAH}):");
    let mut teks = String::new();
    io::stdin().read_line(&mut teks).expect("gagal membaca");
    IdBuku(teks.trim().parse().unwrap_or(0))
}

fn cek_banyak(status: &[StatusBuku; JUMLAH]) {
    println!("Cek beberapa buku. Ketik 0 untuk selesai.");

    while let IdBuku(nomor @ 1..=JUMLAH) = baca_nomor() {
        cek_peminjam(status, IdBuku(nomor));
    }
    println!("Selesai mengecek.");
}

fn main() {
    let mut status = [StatusBuku::Tersedia; JUMLAH];

    loop {
        println!(
            "\n1) Daftar  2) Pinjam  3) Kembalikan  4) Cek  5) Cek banyak  6) Cari  0) Keluar"
        );
        let mut pilihan = String::new();
        io::stdin().read_line(&mut pilihan).expect("gagal membaca");
        match pilihan.trim() {
            "1" => tampilkan(&status),
            "2" => pinjam(&mut status, baca_nomor()),
            "3" => kembalikan(&mut status, baca_nomor()),
            "4" => cek_peminjam(&status, baca_nomor()),
            "5" => cek_banyak(&status),
            "6" => menu_cari(&status),
            "0" => break,
            _ => println!("Pilihan tidak dikenal."),
        }
    }
}
