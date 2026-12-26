import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Contoh résumé: Putri Maharani, Manajer Pemasaran Digital (Indonesia). */
export const PERSONA_MARKETING_ID: Resume = {
  id: "persona-marketing-id",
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
      firstName: plain("Putri"),
      lastName: plain("Maharani"),
      jobTitle: plain("Manajer Pemasaran Digital"),
      email: plain("putri.maharani@example.com"),
      phone: plain("+6281234567890"),
      city: plain("Bandung"),
      province: plain("Jawa Barat"),
      country: plain("Indonesia"),
    },
    links: [
      {
        id: "persona-marketing-id-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/putrimaharani",
      },
      {
        id: "persona-marketing-id-link-website",
        platform: "website",
        url: "putrimaharani.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-marketing-id-summary",
      type: "summary",
      title: "Ringkasan",
      entries: [
        {
          id: "persona-marketing-id-summary-1",
          fields: {
            body: prose(
              p(
                t("Manajer pemasaran digital dengan pengalaman "),
                b("lebih dari 7 tahun"),
                t(
                  " di bidang growth, konten, dan iklan berbayar untuk e-commerce serta perusahaan teknologi. Telah mengelola anggaran iklan sebesar ",
                ),
                b("Rp12 miliar"),
                t(" per tahun dan membangun "),
                i("strategi pemasaran dari awareness hingga konversi"),
                t(
                  " yang menurunkan biaya akuisisi pelanggan. Terbiasa bekerja sama dengan tim penjualan, produk, dan desain untuk menghasilkan kampanye yang terukur.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-id-experience",
      type: "experience",
      title: "Pengalaman",
      entries: [
        {
          id: "persona-marketing-id-experience-1",
          fields: {
            title: plain("Manajer Pemasaran Digital"),
            company: plain("PT Nusantara Dagang Digital"),
            location: plain("Bandung, Indonesia"),
            companyContext: plain(
              "Platform belanja daring dengan 3 juta pengguna",
            ),
            website: plain("nusantaradagang.example.com"),
            startDate: plain("Mar 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Mengelola anggaran iklan "),
                  b("Rp8 miliar"),
                  t(
                    " per tahun di Google Ads, Meta Ads, dan TikTok Ads, dengan penurunan biaya per akuisisi sebesar ",
                  ),
                  b("31%"),
                  t("."),
                ),
                li(
                  t(
                    "Merancang ulang program CRM dan email di HubSpot sehingga pembelian ulang naik dari 18% menjadi ",
                  ),
                  b("27%"),
                  t(" dalam tiga kuartal."),
                ),
                li(
                  t(
                    "Memimpin rencana SEO dan konten berisi 80 artikel yang menaikkan trafik organik sebesar ",
                  ),
                  b("95%"),
                  t(" dalam 14 bulan."),
                ),
                li(
                  t(
                    "Menyusun dasbor atribusi di Google Analytics 4 dan Looker Studio yang memindahkan anggaran ",
                  ),
                  b("Rp1,5 miliar"),
                  t(" ke kanal terbaik."),
                ),
                li(
                  t(
                    "Memimpin tim berisi lima orang dan mengadakan rapat evaluasi mingguan bersama tim penjualan.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-id-experience-2",
          fields: {
            title: plain("Spesialis Pemasaran Digital"),
            company: plain("PT Kopi Senja Indonesia"),
            location: plain("Jakarta, Indonesia"),
            companyContext: plain("Jaringan kedai kopi dengan 90 gerai"),
            website: plain("kopisenja.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Feb 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Menjalankan iklan Meta Ads dan Google Ads dengan ROAS gabungan sebesar ",
                  ),
                  b("5,1x"),
                  t("."),
                ),
                li(
                  t(
                    "Meluncurkan program loyalitas berbasis aplikasi yang menarik ",
                  ),
                  b("240.000"),
                  t(" anggota baru dalam 12 bulan."),
                ),
                li(
                  t("Menjalankan "),
                  b("38"),
                  t(
                    " uji A/B pada halaman pemesanan, sehingga konversi naik dari 2,1% menjadi 3,3%.",
                  ),
                ),
                li(
                  t("Bekerja sama dengan "),
                  b("60"),
                  t(
                    " kreator lokal untuk kampanye musiman dengan jangkauan 4 juta akun.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-id-experience-3",
          fields: {
            title: plain("Staf Pemasaran Digital"),
            company: plain("CV Cipta Kreasi Media"),
            location: plain("Bandung, Indonesia"),
            companyContext: plain(""),
            website: plain("ciptakreasi.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("Mengelola konten media sosial untuk "),
                  b("10"),
                  t(" klien UMKM dengan rata-rata tingkat interaksi 6,4%."),
                ),
                li(
                  t(
                    "Menyusun laporan kinerja bulanan di Google Analytics yang dipakai klien untuk menentukan anggaran.",
                  ),
                ),
                li(
                  t("Mengoordinasikan 15 acara dan webinar dengan total "),
                  b("2.800"),
                  t(" pendaftar."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-id-projects",
      type: "projects",
      title: "Kampanye",
      entries: [
        {
          id: "persona-marketing-id-projects-1",
          fields: {
            title: plain("Kampanye Harbolnas 12.12"),
            company: plain("Pemimpin kampanye"),
            website: plain("nusantaradagang.example.com/1212"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("Merencanakan kampanye lintas kanal dengan anggaran "),
                  b("Rp2,4 miliar"),
                  t(" selama sembilan hari."),
                ),
                li(
                  t("Menghasilkan penjualan "),
                  b("Rp31 miliar"),
                  t(", naik 42% dari tahun sebelumnya."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-marketing-id-projects-2",
          fields: {
            title: plain("Program Kopi Senja Rewards"),
            company: plain("Pemilik kanal iklan berbayar"),
            website: plain("kopisenja.example.com/rewards"),
            startDate: plain("2020"),
            endDate: plain("2020"),
            description: prose(
              ul(
                li(
                  t("Mengelola anggaran Rp900 juta dan mencapai "),
                  b("240.000"),
                  t(" pengunduhan aplikasi."),
                ),
                li(
                  t("Menerbitkan strategi lengkapnya sebagai "),
                  link(
                    "studi kasus terbuka",
                    "https://putrimaharani.example.com/kopi-senja-rewards",
                  ),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-id-education",
      type: "education",
      title: "Pendidikan",
      entries: [
        {
          id: "persona-marketing-id-education-1",
          fields: {
            institution: plain("Universitas Padjadjaran"),
            degree: plain(
              "Sarjana Ilmu Komunikasi, Konsentrasi Hubungan Masyarakat",
            ),
            location: plain("Bandung, Indonesia"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t("Lulus dengan "),
                b("IPK 3,62"),
                t(
                  ". Mata kuliah: riset pasar, komunikasi pemasaran terpadu, dan analitik digital. Ketua divisi publikasi himpunan mahasiswa.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-marketing-id-certifications",
      type: "certifications",
      title: "Sertifikat",
      entries: [
        {
          id: "persona-marketing-id-certifications-1",
          fields: {
            name: plain("Google Ads Search Certification"),
            issuer: plain("Google"),
            url: plain("skillshop.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-id-certifications-2",
          fields: {
            name: plain("HubSpot Inbound Marketing Certification"),
            issuer: plain("HubSpot Academy"),
            url: plain("academy.example.com/verify"),
          },
        },
        {
          id: "persona-marketing-id-certifications-3",
          fields: {
            name: plain("Sertifikasi Kompetensi Pemasaran Digital"),
            issuer: plain("BNSP"),
            url: plain("bnsp.example.com/verifikasi"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-id-skills",
      type: "skills",
      title: "Keahlian",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-id-skills-1",
          fields: {
            name: plain("Iklan berbayar (Google Ads, Meta Ads, TikTok Ads)"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-id-skills-2",
          fields: {
            name: plain("SEO dan strategi konten"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-marketing-id-skills-3",
          fields: {
            name: plain("Google Analytics 4"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-id-skills-4",
          fields: {
            name: plain("HubSpot dan email marketing"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-id-skills-5",
          fields: {
            name: plain("Uji A/B dan optimasi konversi"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-id-skills-6",
          fields: {
            name: plain("Perencanaan dan peramalan anggaran"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-marketing-id-skills-7",
          fields: {
            name: plain("Pemodelan atribusi"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-id-skills-8",
          fields: {
            name: plain("Dasbor Looker Studio"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-marketing-id-skills-9",
          fields: { name: plain("Kepemimpinan tim"), level: plain("Advanced") },
        },
        {
          id: "persona-marketing-id-skills-10",
          fields: {
            name: plain("Penulisan naskah iklan"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-marketing-id-languages",
      type: "languages",
      title: "Bahasa",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-marketing-id-languages-1",
          fields: { name: plain("Bahasa Indonesia"), level: plain("Native") },
        },
        {
          id: "persona-marketing-id-languages-2",
          fields: {
            name: plain("Bahasa Inggris"),
            level: plain("Professional"),
          },
        },
        {
          id: "persona-marketing-id-languages-3",
          fields: { name: plain("Bahasa Sunda"), level: plain("Native") },
        },
      ],
    },
  ],
};
