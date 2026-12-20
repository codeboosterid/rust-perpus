use std::io;

//Data buku tidak pernah berubah -> const
const JUMLAH: usize = 5;
const KATALOG: [(&str, &str, u16); JUMLAH] = [
    ("Laskar Pelangi", "Andrea Hirata", 2005),
    ("Bumi Manusia", "Pramoedya", 1980),
    ("Ronggeng Dukuh Paruk", "Ahmad Tohari", 1982),
    ("Negeri 5 Menara", "A. Fuadi", 2009),
    ("Cantik Itu Luka", "Eka Kurniawan", 2002),
];

fn tampilkan(dipinjam: &[bool; JUMLAH]) {
    for i in 0..JUMLAH {
        let (judul, penulis, tahun) = KATALOG[i];
        let status = if dipinjam[i] { "Dipinjam" } else { "Tersedia" };
        println!("{}. {judul} - {penulis} ({tahun}) [{status}]", i + 1);
    }
}

fn pinjam(dipinjam: &mut [bool; JUMLAH], nomor: usize) {
    if nomor == 0 || nomor > JUMLAH {
        println!("Nomor {nomor} tidak ada");
        return;
    }

    let i = nomor - 1;
    if dipinjam[i] {
        println!("Maaf, \"{}\" sedang dipinjam.", KATALOG[i].0);
    } else {
        dipinjam[i] = true;
        println!("Berhasil meminjam \"{}\".", KATALOG[i].0);
    }
}

fn kembalikan(dipinjam: &mut [bool; JUMLAH], nomor: usize) {
    if nomor == 0 || nomor > JUMLAH {
        println!("Nomor {nomor} tidak ada");
        return;
    }

    let i = nomor - 1;
    if !dipinjam[i] {
        println!("\"{}\" tidak sedang dipinjam.", KATALOG[i].0);
    } else {
        dipinjam[i] = false;
        println!("Terimakasih \"{}\" sudah kembali.", KATALOG[i].0);
    }
}

fn baca_nomor() -> usize {
    println!("Nomor buku (1-{JUMLAH}):");
    let mut teks = String::new();
    io::stdin().read_line(&mut teks).expect("gagal membaca");
    teks.trim().parse().unwrap_or(0)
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
