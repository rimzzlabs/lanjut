import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Contoh bisnis berbahasa Indonesia: Rina Kusumawardhani, analis keuangan di Surabaya. */
export const PERSONA_BUSINESS_ID: Resume = {
  id: "persona-business-id",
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
      firstName: plain("Rina"),
      lastName: plain("Kusumawardhani"),
      jobTitle: plain("Analis Keuangan Senior"),
      email: plain("rina.kusumawardhani@example.com"),
      phone: plain("+6281234560148"),
      city: plain("Surabaya"),
      province: plain("Jawa Timur"),
      country: plain("Indonesia"),
    },
    links: [
      {
        id: "persona-business-id-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/rinakusumawardhani",
      },
      {
        id: "persona-business-id-link-website",
        platform: "website",
        url: "rinakusumawardhani.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-business-id-summary",
      type: "summary",
      title: "Ringkasan",
      entries: [
        {
          id: "persona-business-id-summary-1",
          fields: {
            body: prose(
              p(
                t("Analis keuangan dengan pengalaman "),
                b("9 tahun"),
                t(
                  " di perencanaan dan analisis keuangan (FP&A) untuk industri makanan dan logistik. Menyusun ",
                ),
                i("anggaran"),
                t(
                  ", proyeksi, dan laporan direksi yang dipakai manajemen untuk mengambil keputusan. Memimpin perencanaan bisnis dengan pendapatan ",
                ),
                b("Rp 3,2 triliun"),
                t(
                  " dan mempersingkat siklus proyeksi bulanan dari 9 hari menjadi 4 hari. Lulus CFA Level II, mahir Excel, SQL, dan Power BI.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-id-experience",
      type: "experience",
      title: "Pengalaman",
      entries: [
        {
          id: "persona-business-id-experience-1",
          fields: {
            title: plain("Analis Keuangan Senior"),
            company: plain("PT Nusantara Pangan Sejahtera"),
            location: plain("Surabaya, Indonesia"),
            companyContext: plain(
              "Produsen makanan kemasan dengan pendapatan Rp 3,2 triliun per tahun",
            ),
            website: plain("nusantarapangan.example.com"),
            startDate: plain("Apr 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Memegang anggaran tahunan dan "),
                  b("rencana 3 tahun"),
                  t(" divisi makanan ringan dengan pendapatan "),
                  b("Rp 3,2 triliun"),
                  t(" dan 14 pusat biaya."),
                ),
                li(
                  t(
                    "Membangun ulang proyeksi bergulir berbasis driver, menaikkan akurasi dari 88% menjadi ",
                  ),
                  b("96%"),
                  t(" dalam dua kuartal."),
                ),
                li(
                  t("Menemukan penghematan biaya promosi "),
                  b("Rp 48 miliar"),
                  t(
                    " lewat analisis ROI promosi, lalu diterapkan oleh tim penjualan dan pemasaran.",
                  ),
                ),
                li(
                  t(
                    "Mempersingkat siklus proyeksi bulanan dari 9 hari menjadi ",
                  ),
                  b("4 hari"),
                  t(
                    " dengan mengotomatiskan penarikan data lewat SQL dan Power BI.",
                  ),
                ),
                li(
                  t(
                    "Memaparkan hasil triwulan kepada direktur keuangan dan dewan komisaris, serta membimbing dua analis junior.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-id-experience-2",
          fields: {
            title: plain("Analis Keuangan"),
            company: plain("PT Samudra Logistik Mandiri"),
            location: plain("Semarang, Indonesia"),
            companyContext: plain(
              "Perusahaan angkutan barang dengan 1.200 truk",
            ),
            website: plain("samudralogistik.example.com"),
            startDate: plain("Agu 2018"),
            endDate: plain("Mar 2021"),
            description: prose(
              ul(
                li(
                  t("Memodelkan profitabilitas "),
                  b("220"),
                  t(
                    " rute pengiriman dan menaikkan tarif pada 30 rute terlemah, menambah margin ",
                  ),
                  b("Rp 21 miliar"),
                  t("."),
                ),
                li(
                  t(
                    "Menyusun rencana belanja modal peremajaan armada senilai ",
                  ),
                  b("Rp 310 miliar"),
                  t(
                    ", termasuk skenario sewa dan beli yang ditinjau direktur keuangan.",
                  ),
                ),
                li(
                  t(
                    "Menurunkan selisih anggaran dan realisasi biaya bahan bakar dari 11% menjadi ",
                  ),
                  b("4%"),
                  t(" dengan dasbor mingguan."),
                ),
                li(
                  t("Mendukung "),
                  link(
                    "kajian armada listrik",
                    "https://example.com/samudra-ev",
                  ),
                  t(" dengan model total biaya kepemilikan."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-id-experience-3",
          fields: {
            title: plain("Staf Akuntansi"),
            company: plain("PT Mitra Artha Sekuritas"),
            location: plain("Jakarta, Indonesia"),
            companyContext: plain(""),
            website: plain("mitraartha.example.com"),
            startDate: plain("Jul 2016"),
            endDate: plain("Jul 2018"),
            description: prose(
              ul(
                li(
                  t("Menutup pembukuan "),
                  b("12"),
                  t(
                    " perusahaan portofolio setiap bulan dan merekonsiliasi saldo antarperusahaan sampai nol.",
                  ),
                ),
                li(
                  t("Mengotomatiskan lembar kerja konsolidasi, menghemat "),
                  b("15 jam"),
                  t(" setiap penutupan buku."),
                ),
                li(t("Mendukung dua audit eksternal tanpa temuan material.")),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-id-internship",
      type: "internship",
      title: "Magang",
      entries: [
        {
          id: "persona-business-id-internship-1",
          fields: {
            title: plain("Magang Keuangan"),
            company: plain("PT Bank Kencana Persada"),
            location: plain("Malang, Indonesia"),
            companyContext: plain("Bank ritel regional"),
            website: plain("bankkencana.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Aug 2015"),
            description: prose(
              ul(
                li(
                  t("Menganalisis "),
                  b("1.500"),
                  t(
                    " berkas kredit usaha kecil dan menandai 40 berkas dengan data perjanjian yang belum lengkap.",
                  ),
                ),
                li(
                  t("Menyusun proyeksi simpanan "),
                  b("12 bulan"),
                  t(" yang dipakai tim cabang untuk perencanaan likuiditas."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-id-education",
      type: "education",
      title: "Pendidikan",
      entries: [
        {
          id: "persona-business-id-education-1",
          fields: {
            institution: plain("Institut Bisnis Nusantara"),
            degree: plain("S2 Manajemen Keuangan (kelas karyawan)"),
            location: plain("Surabaya, Indonesia"),
            startDate: plain("2019"),
            endDate: plain("2021"),
            details: prose(
              p(
                t(
                  "Lulus dengan predikat sangat memuaskan (IPK 3,85). Mata kuliah: valuasi, struktur modal, dan pemodelan keuangan. Finalis kompetisi studi kasus nasional.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-business-id-education-2",
          fields: {
            institution: plain("Universitas Cendana Raya"),
            degree: plain("S1 Akuntansi"),
            location: plain("Malang, Indonesia"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t(
                  "Lulus cum laude (IPK 3,72). Bendahara Klub Investasi kampus yang mengelola dana mahasiswa sebesar ",
                ),
                b("Rp 600 juta"),
                t("."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-business-id-certifications",
      type: "certifications",
      title: "Sertifikat",
      entries: [
        {
          id: "persona-business-id-certifications-1",
          fields: {
            name: plain("Chartered Financial Analyst (CFA) Level II (lulus)"),
            issuer: plain("CFA Institute"),
            url: plain("cfainstitute.org/verify"),
          },
        },
        {
          id: "persona-business-id-certifications-2",
          fields: {
            name: plain("Financial Modeling & Valuation Analyst (FMVA)"),
            issuer: plain("Corporate Finance Institute"),
            url: plain("corporatefinanceinstitute.com/verify"),
          },
        },
      ],
    },
    {
      id: "persona-business-id-skills",
      type: "skills",
      title: "Keahlian",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-id-skills-1",
          fields: { name: plain("Pemodelan keuangan"), level: plain("Expert") },
        },
        {
          id: "persona-business-id-skills-2",
          fields: {
            name: plain("Penganggaran & proyeksi"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-id-skills-3",
          fields: {
            name: plain("Excel (Power Query, VBA)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-business-id-skills-4",
          fields: { name: plain("Analisis selisih"), level: plain("Advanced") },
        },
        {
          id: "persona-business-id-skills-5",
          fields: { name: plain("SQL"), level: plain("Advanced") },
        },
        {
          id: "persona-business-id-skills-6",
          fields: { name: plain("Power BI"), level: plain("Advanced") },
        },
        {
          id: "persona-business-id-skills-7",
          fields: {
            name: plain("SAP & Oracle EPM"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-business-id-skills-8",
          fields: {
            name: plain("Valuasi (DCF, pembanding)"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-business-id-languages",
      type: "languages",
      title: "Bahasa",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-business-id-languages-1",
          fields: { name: plain("Bahasa Indonesia"), level: plain("Native") },
        },
        {
          id: "persona-business-id-languages-2",
          fields: {
            name: plain("Bahasa Inggris"),
            level: plain("Professional"),
          },
        },
        {
          id: "persona-business-id-languages-3",
          fields: { name: plain("Bahasa Mandarin"), level: plain("Basic") },
        },
      ],
    },
  ],
};
