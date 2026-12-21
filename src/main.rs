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

#[derive(Debug, Clone, Copy)]
struct IdBuku(usize);
const KATALOG: [Buku; JUMLAH] = [
    Buku::baru("Laskar Pelangi")
        .penulis("Andrea Hirata")
        .tahun(2025),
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

fn tampilkan(dipinjam: &[bool; JUMLAH]) {
    for i in 0..JUMLAH {
        let buku = &KATALOG[i];
        let status = if dipinjam[i] { "Dipinjam" } else { "Tersedia" };
        println!("{}. {} [{}]", i + 1, buku.info(), status);
    } // ← penutup for
} // ← penutup fn

fn pinjam(dipinjam: &mut [bool; JUMLAH], id: IdBuku) {
    let nomor = id.0;
    if nomor == 0 || nomor > JUMLAH {
        println!("Nomor {nomor} tidak ada");
        return;
    }

    let i = nomor - 1;
    if dipinjam[i] {
        println!("Maaf, \"{}\" sedang dipinjam.", KATALOG[i].judul);
    } else {
        dipinjam[i] = true;
        println!("Berhasil meminjam \"{}\".", KATALOG[i].judul);
    }
}

fn kembalikan(dipinjam: &mut [bool; JUMLAH], id: IdBuku) {
    let nomor = id.0;

    if nomor == 0 || nomor > JUMLAH {
        println!("Nomor {nomor} tidak ada");
        return;
    }

    let i = nomor - 1;
    if !dipinjam[i] {
        println!("\"{}\" tidak sedang dipinjam.", KATALOG[i].judul);
    } else {
        dipinjam[i] = false;
        println!("Terimakasih \"{}\" sudah kembali.", KATALOG[i].judul);
    }
}

fn baca_nomor() -> IdBuku {
    println!("Nomor buku (1-{JUMLAH}):");
    let mut teks = String::new();
    io::stdin().read_line(&mut teks).expect("gagal membaca");
    IdBuku(teks.trim().parse().unwrap_or(0))
}

fn main() {
    let mut dipinjam = [false; JUMLAH];
    loop {
        println!("\n1) Daftar  2) Pinjam  3) Kembalikan  0) Keluar");
        let mut pilihan = String::new();
        io::stdin().read_line(&mut pilihan).expect("gagal membaca");
        match pilihan.trim() {
            "1" => tampilkan(&dipinjam),
            "2" => pinjam(&mut dipinjam, baca_nomor()),
            "3" => kembalikan(&mut dipinjam, baca_nomor()),
            "0" => break,
            _ => println!("Pilihan tidak dikenal."),
        }
    }
}
