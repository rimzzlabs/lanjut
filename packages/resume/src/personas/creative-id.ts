import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Contoh kreatif berbahasa Indonesia: Sekar Prameswari, Desainer Brand Senior di Bandung. */
export const PERSONA_CREATIVE_ID: Resume = {
  id: "persona-creative-id",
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
      firstName: plain("Sekar"),
      lastName: plain("Prameswari"),
      jobTitle: plain("Desainer Brand Senior"),
      email: plain("sekar.prameswari@example.com"),
      phone: plain("+6281322001478"),
      city: plain("Bandung"),
      province: plain("Jawa Barat"),
      country: plain("Indonesia"),
    },
    links: [
      {
        id: "persona-creative-id-link-behance",
        platform: "behance",
        url: "behance.net/sekarprameswari",
      },
      {
        id: "persona-creative-id-link-instagram",
        platform: "instagram",
        url: "instagram.com/sekar.designs",
      },
      {
        id: "persona-creative-id-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/sekarprameswari",
      },
    ],
  },
  sections: [
    {
      id: "persona-creative-id-summary",
      type: "summary",
      title: "Ringkasan",
      entries: [
        {
          id: "persona-creative-id-summary-1",
          fields: {
            body: prose(
              p(
                t("Desainer brand dengan pengalaman "),
                b("9 tahun"),
                t(
                  " membangun identitas visual, sistem editorial, dan kampanye peluncuran untuk klien UMKM hingga merek nasional. Terbiasa mengubah brief yang belum jelas menjadi ",
                ),
                i("bahasa visual yang konsisten"),
                t(
                  " dan mudah diterapkan tim. Kuat di tipografi, arahan seni, dan fasilitasi workshop strategi.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-id-experience",
      type: "experience",
      title: "Pengalaman Kerja",
      entries: [
        {
          id: "persona-creative-id-experience-1",
          fields: {
            title: plain("Desainer Brand Senior"),
            company: plain("Studio Lintang Kreatif"),
            location: plain("Bandung, Jawa Barat"),
            companyContext: plain(
              "Studio branding independen dengan 20 desainer dan penulis",
            ),
            website: plain("lintangkreatif.example.com"),
            startDate: plain("Mar 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Memimpin proyek identitas visual dari riset hingga panduan merek untuk ",
                  ),
                  b("15 klien"),
                  t(
                    " per tahun, dari kedai kopi lokal hingga produsen kosmetik.",
                  ),
                ),
                li(
                  t(
                    "Menyusun ulang templat panduan merek studio sehingga waktu serah terima turun ",
                  ),
                  b("30%"),
                  t(
                    " dan revisi klien berkurang dari empat menjadi dua putaran.",
                  ),
                ),
                li(
                  t(
                    "Menjadi art director kampanye Ramadan untuk merek camilan yang menjangkau ",
                  ),
                  b("3,1 juta"),
                  t(" orang dan menaikkan penjualan "),
                  b("20%"),
                  t("."),
                ),
                li(
                  t(
                    "Memandu workshop penamaan dan positioning bersama pendiri usaha, lalu menulis dokumen strateginya.",
                  ),
                ),
                li(
                  t(
                    "Membimbing tiga desainer junior dan meninjau pilihan huruf serta warna sebelum presentasi klien.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-id-experience-2",
          fields: {
            title: plain("Desainer Grafis"),
            company: plain("Agensi Rancang Nusantara"),
            location: plain("Jakarta"),
            companyContext: plain(""),
            website: plain("rancangnusantara.example.com"),
            startDate: plain("Jul 2018"),
            endDate: plain("Feb 2021"),
            description: prose(
              ul(
                li(
                  t("Merancang sistem visual untuk lebih dari "),
                  b("25"),
                  t(
                    " merek ritel dan makanan, termasuk logo, kemasan, dan papan petunjuk.",
                  ),
                ),
                li(
                  t(
                    "Membuat sistem kemasan modular untuk merek jamu yang menekan biaya cetak ",
                  ),
                  b("18%"),
                  t(" pada "),
                  b("12 varian"),
                  t(" produk."),
                ),
                li(
                  t(
                    "Bekerja dengan penulis iklan untuk menyusun panduan gaya bahasa yang dipakai tim penjualan.",
                  ),
                ),
                li(
                  t("Memenangkan "),
                  b("6 dari 8"),
                  t(" pitch klien pada tahun terakhir."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-id-experience-3",
          fields: {
            title: plain("Desainer Grafis Junior"),
            company: plain("Penerbit Cakra Media"),
            location: plain("Yogyakarta"),
            companyContext: plain(""),
            website: plain("cakramedia.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("Jun 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Menata buku, poster, dan majalah triwulanan di InDesign untuk penerbit independen.",
                  ),
                ),
                li(
                  t("Menyiapkan berkas siap cetak untuk lebih dari "),
                  b("50"),
                  t(" judul tanpa kesalahan cetak ulang."),
                ),
                li(
                  t("Merombak grid majalah sehingga jumlah pelanggan naik "),
                  b("10%"),
                  t(" pada tahun pertama."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-id-education",
      type: "education",
      title: "Pendidikan",
      entries: [
        {
          id: "persona-creative-id-education-1",
          fields: {
            institution: plain("Institut Seni dan Desain Parahyangan"),
            degree: plain("S.Sn. Desain Komunikasi Visual"),
            location: plain("Bandung, Jawa Barat"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("Lulus cum laude (IPK 3,78). Skripsi tentang "),
                i("sistem penanda arah untuk museum kecil"),
                t(". Asisten dosen studio tipografi."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-id-education-2",
          fields: {
            institution: plain("Lokakarya Tipografi Nusantara"),
            degree: plain("Sertifikat Tipografi Lanjutan"),
            location: plain("Bandung, Jawa Barat"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Kursus paruh waktu tentang desain huruf, lettering, dan font variabel.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-id-projects",
      type: "projects",
      title: "Karya Pilihan",
      entries: [
        {
          id: "persona-creative-id-projects-1",
          fields: {
            title: plain("Rebranding Kopi Dago"),
            company: plain("Desainer utama"),
            website: plain("sekarprameswari.example.com/kopi-dago"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("Membangun ulang identitas, kemasan, dan interior "),
                  b("5"),
                  t(" gerai untuk roaster regional."),
                ),
                li(
                  t("Kunjungan gerai naik "),
                  b("25%"),
                  t(" pada kuartal setelah peluncuran."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-id-projects-2",
          fields: {
            title: plain("Seri Poster Pasar Seni"),
            company: plain("Art director"),
            website: plain("sekarprameswari.example.com/pasar-seni"),
            startDate: plain("2020"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Mengarahkan seri poster tahunan untuk kolektif seni berisi ",
                  ),
                  b("35 studio"),
                  t(" dengan cetak dua warna."),
                ),
                li(
                  t("Seri lengkap ada di "),
                  link(
                    "sekarprameswari.example.com",
                    "https://sekarprameswari.example.com/pasar-seni",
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
      id: "persona-creative-id-awards",
      type: "custom",
      variant: "list",
      title: "Penghargaan",
      entries: [
        {
          id: "persona-creative-id-awards-1",
          fields: {
            title: plain("Medali Emas, Desain Kemasan"),
            subtitle: plain("Penghargaan Desain Nusantara"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Untuk sistem Kopi Dago, terpilih dari "),
                b("280"),
                t(" peserta."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-id-awards-2",
          fields: {
            title: plain("Desainer Muda Terbaik"),
            subtitle: plain("Himpunan Kreator Bandung"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            description: prose(
              p(
                t(
                  "Diberikan untuk lini kemasan jamu di Agensi Rancang Nusantara.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-id-skills",
      type: "skills",
      title: "Keahlian",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-id-skills-1",
          fields: { name: plain("Identitas brand"), level: plain("Expert") },
        },
        {
          id: "persona-creative-id-skills-2",
          fields: { name: plain("Tipografi"), level: plain("Expert") },
        },
        {
          id: "persona-creative-id-skills-3",
          fields: { name: plain("Arahan seni"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-id-skills-4",
          fields: { name: plain("Desain kemasan"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-id-skills-5",
          fields: { name: plain("Adobe Illustrator"), level: plain("Expert") },
        },
        {
          id: "persona-creative-id-skills-6",
          fields: { name: plain("Adobe InDesign"), level: plain("Expert") },
        },
        {
          id: "persona-creative-id-skills-7",
          fields: { name: plain("Figma"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-id-skills-8",
          fields: {
            name: plain("Dasar motion (After Effects)"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-creative-id-skills-9",
          fields: {
            name: plain("Fasilitasi workshop"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-id-skills-10",
          fields: {
            name: plain("Kolaborasi dengan penulis"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-creative-id-languages",
      type: "languages",
      title: "Bahasa",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-id-languages-1",
          fields: { name: plain("Bahasa Indonesia"), level: plain("Native") },
        },
        {
          id: "persona-creative-id-languages-2",
          fields: {
            name: plain("Bahasa Inggris"),
            level: plain("Professional"),
          },
        },
        {
          id: "persona-creative-id-languages-3",
          fields: { name: plain("Bahasa Sunda"), level: plain("Native") },
        },
      ],
    },
  ],
};
