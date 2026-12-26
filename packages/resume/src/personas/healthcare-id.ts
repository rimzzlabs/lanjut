import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Contoh résumé: Ayu Lestari, Perawat ICU (Bandung, Indonesia). */
export const PERSONA_HEALTHCARE_ID: Resume = {
  id: "persona-healthcare-id",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "id",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Ayu"),
      lastName: plain("Lestari"),
      jobTitle: plain("Perawat Ruang Intensif (ICU)"),
      email: plain("ayu.lestari@example.com"),
      phone: plain("+6281234567890"),
      city: plain("Bandung"),
      province: plain("Jawa Barat"),
      country: plain("Indonesia"),
    },
    links: [
      {
        id: "persona-healthcare-id-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/ayulestarinurse",
      },
    ],
  },
  sections: [
    {
      id: "persona-healthcare-id-summary",
      type: "summary",
      title: "Ringkasan",
      entries: [
        {
          id: "persona-healthcare-id-summary-1",
          fields: {
            body: prose(
              p(
                t("Perawat dengan pengalaman "),
                b("lebih dari 7 tahun"),
                t(
                  " di ruang rawat intensif dan instalasi gawat darurat. Terampil mengelola ventilator, pemantauan hemodinamik, dan penanganan henti jantung, dengan komitmen pada ",
                ),
                i("keselamatan pasien"),
                t(
                  ". Terbiasa bekerja dalam tim lintas profesi dan membimbing perawat baru.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-id-experience",
      type: "experience",
      title: "Pengalaman",
      entries: [
        {
          id: "persona-healthcare-id-experience-1",
          fields: {
            title: plain("Ketua Tim Perawat ICU"),
            company: plain("RS Cahaya Pasundan"),
            location: plain("Bandung, Jawa Barat"),
            companyContext: plain(
              "Rumah sakit rujukan tipe B dengan 420 tempat tidur",
            ),
            website: plain("cahayapasundan.example.com"),
            startDate: plain("Mar 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Memimpin "),
                  b("14 perawat"),
                  t(
                    " per shift di ICU 16 tempat tidur dan membagi pasien sesuai tingkat kegawatan.",
                  ),
                ),
                li(
                  t(
                    "Menyusun paket pencegahan infeksi aliran darah yang menurunkan angka kejadian sebesar ",
                  ),
                  b("35%"),
                  t(" dalam satu tahun."),
                ),
                li(
                  t(
                    "Menangani pasien dengan ventilator mekanik dan obat vasoaktif, dengan tingkat keberhasilan penyapihan ventilator ",
                  ),
                  b("82%"),
                  t("."),
                ),
                li(
                  t("Membimbing "),
                  b("10 perawat baru"),
                  t(" hingga lulus penilaian kompetensi 3 bulan."),
                ),
                li(
                  t(
                    "Menjadi narasumber pelatihan resusitasi jantung paru internal untuk ",
                  ),
                  b("150 staf"),
                  t(" rumah sakit."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-id-experience-2",
          fields: {
            title: plain("Perawat Pelaksana, Instalasi Gawat Darurat"),
            company: plain("RSUD Tirta Kencana"),
            location: plain("Cimahi, Jawa Barat"),
            companyContext: plain("Rumah sakit daerah dengan 300 tempat tidur"),
            website: plain("tirtakencana.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Feb 2022"),
            description: prose(
              ul(
                li(
                  t("Melakukan triase untuk rata-rata "),
                  b("120 pasien"),
                  t(
                    " per hari dengan waktu tunggu pasien merah di bawah 5 menit.",
                  ),
                ),
                li(
                  t(
                    "Ikut tim penanganan lonjakan pasien COVID-19 dan merawat hingga ",
                  ),
                  b("8 pasien"),
                  t(" dengan oksigen aliran tinggi dalam satu shift."),
                ),
                li(
                  t(
                    "Menyusun alur serah terima pasien ke ICU yang memangkas waktu pemindahan dari 45 menit menjadi ",
                  ),
                  b("25 menit"),
                  t("."),
                ),
                li(
                  t(
                    "Mencatat asuhan keperawatan secara lengkap dengan hasil audit rekam medis di atas ",
                  ),
                  b("96%"),
                  t("."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-id-experience-3",
          fields: {
            title: plain("Perawat Pelaksana, Rawat Inap Bedah"),
            company: plain("RS Bhakti Medika"),
            location: plain("Bandung, Jawa Barat"),
            companyContext: plain("Rumah sakit swasta dengan 180 tempat tidur"),
            website: plain("bhaktimedika.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("Merawat "),
                  b("8 pasien"),
                  t(
                    " pasca operasi per shift, termasuk perawatan luka dan pemantauan nyeri.",
                  ),
                ),
                li(
                  t("Menurunkan kejadian pasien jatuh sebesar "),
                  b("30%"),
                  t(" melalui penilaian risiko di setiap awal shift."),
                ),
                li(
                  t(
                    "Memberi edukasi pulang kepada pasien dan keluarga, dengan skor kepuasan unit naik menjadi ",
                  ),
                  b("4,6 dari 5"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-id-internship",
      type: "internship",
      title: "Praktik Klinik",
      entries: [
        {
          id: "persona-healthcare-id-internship-1",
          fields: {
            title: plain("Mahasiswa Profesi Ners, Stase Keperawatan Kritis"),
            company: plain("RS Cahaya Pasundan"),
            location: plain("Bandung, Jawa Barat"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Jan 2017"),
            endDate: plain("Jun 2017"),
            description: prose(
              ul(
                li(
                  t("Menjalani "),
                  b("240 jam"),
                  t(
                    " praktik terbimbing di ICU dan unit jantung di bawah pembimbing klinik.",
                  ),
                ),
                li(
                  t(
                    "Menyusun laporan kasus tentang pencegahan pneumonia terkait ventilator untuk unit.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-id-internship-2",
          fields: {
            title: plain("Mahasiswa Profesi Ners, Stase Gawat Darurat"),
            company: plain("RSUD Tirta Kencana"),
            location: plain("Cimahi, Jawa Barat"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Sep 2016"),
            endDate: plain("Dec 2016"),
            description: prose(
              ul(
                li(
                  t("Berlatih triase dan perawatan luka selama "),
                  b("160 jam"),
                  t(" praktik terbimbing."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-id-organizations",
      type: "organizations",
      title: "Kegiatan Sosial",
      entries: [
        {
          id: "persona-healthcare-id-organizations-1",
          fields: {
            role: plain("Relawan Kesehatan"),
            organization: plain("Posyandu Lansia Kelurahan Sukamaju"),
            startDate: plain("Apr 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Memeriksa tekanan darah dan gula darah untuk sekitar "),
                  b("120 lansia"),
                  t(" setiap bulan."),
                ),
                li(
                  t("Merujuk warga dengan hasil tinggi ke puskesmas terdekat."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-id-organizations-2",
          fields: {
            role: plain("Ketua Divisi Pengabdian Masyarakat"),
            organization: plain(
              "Himpunan Mahasiswa Keperawatan, Universitas Nusa Kencana",
            ),
            startDate: plain("2015"),
            endDate: plain("2016"),
            description: prose(
              ul(
                li(
                  t("Mengadakan pelatihan pertolongan pertama untuk "),
                  b("300 siswa"),
                  t(" sekolah menengah."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-id-education",
      type: "education",
      title: "Pendidikan",
      entries: [
        {
          id: "persona-healthcare-id-education-1",
          fields: {
            institution: plain("Universitas Nusa Kencana"),
            degree: plain("Profesi Ners"),
            location: plain("Bandung, Jawa Barat"),
            startDate: plain("2016"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("Lulus dengan predikat sangat memuaskan. Lihat "),
                link("profil program", "https://nusakencana.example.com/ners"),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-id-education-2",
          fields: {
            institution: plain("Universitas Nusa Kencana"),
            degree: plain("Sarjana Keperawatan (S.Kep.)"),
            location: plain("Bandung, Jawa Barat"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "IPK 3,72 dari 4,00. Aktif di himpunan mahasiswa keperawatan dan penerima beasiswa prestasi.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-id-certifications",
      type: "certifications",
      title: "Sertifikat",
      entries: [
        {
          id: "persona-healthcare-id-certifications-1",
          fields: {
            name: plain("Surat Tanda Registrasi (STR) Perawat"),
            issuer: plain("Majelis Tenaga Kesehatan Indonesia"),
            url: plain("mtki.example.go.id/str"),
          },
        },
        {
          id: "persona-healthcare-id-certifications-2",
          fields: {
            name: plain("Pelatihan Keperawatan Intensif Dasar"),
            issuer: plain("Perhimpunan Perawat Kritis Indonesia"),
            url: plain("ppki.example.org/sertifikat"),
          },
        },
        {
          id: "persona-healthcare-id-certifications-3",
          fields: {
            name: plain("Advanced Cardiac Life Support (ACLS)"),
            issuer: plain(
              "Perhimpunan Dokter Spesialis Kardiovaskular Indonesia",
            ),
            url: plain("pdski.example.org/acls"),
          },
        },
        {
          id: "persona-healthcare-id-certifications-4",
          fields: {
            name: plain("Basic Life Support (BLS)"),
            issuer: plain(
              "Perhimpunan Dokter Spesialis Kardiovaskular Indonesia",
            ),
            url: plain("pdski.example.org/bls"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-id-skills",
      type: "skills",
      title: "Keahlian",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-id-skills-1",
          fields: {
            name: plain("Pengelolaan ventilator mekanik"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-id-skills-2",
          fields: {
            name: plain("Pemantauan hemodinamik"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-id-skills-3",
          fields: {
            name: plain("Obat vasoaktif dan sedasi"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-id-skills-4",
          fields: {
            name: plain("Resusitasi jantung paru"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-id-skills-5",
          fields: {
            name: plain("Triase gawat darurat"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-id-skills-6",
          fields: { name: plain("Perawatan luka"), level: plain("Advanced") },
        },
        {
          id: "persona-healthcare-id-skills-7",
          fields: {
            name: plain("Rekam medis elektronik"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-id-skills-8",
          fields: {
            name: plain("Edukasi pasien dan keluarga"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-id-skills-9",
          fields: {
            name: plain("Bimbingan perawat baru"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-healthcare-id-skills-10",
          fields: {
            name: plain("Pencegahan infeksi"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-id-languages",
      type: "languages",
      title: "Bahasa",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-id-languages-1",
          fields: { name: plain("Indonesia"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-id-languages-2",
          fields: { name: plain("Sunda"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-id-languages-3",
          fields: { name: plain("Inggris"), level: plain("Professional") },
        },
      ],
    },
  ],
};
