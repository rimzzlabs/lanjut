import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Ejemplo creativo en español: Valentina Morales, directora de arte y diseñadora de marca en Buenos Aires. */
export const PERSONA_CREATIVE_ES: Resume = {
  id: "persona-creative-es",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled résumé",
  templateId: "awal",
  language: "es",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Valentina"),
      lastName: plain("Morales"),
      jobTitle: plain("Diseñadora de marca sénior"),
      email: plain("valentina.morales@example.com"),
      phone: plain("+541143210142"),
      city: plain("Buenos Aires"),
      province: plain("CABA"),
      country: plain("Argentina"),
    },
    links: [
      {
        id: "persona-creative-es-link-behance",
        platform: "behance",
        url: "behance.net/valentinamorales",
      },
      {
        id: "persona-creative-es-link-website",
        platform: "website",
        url: "valentinamorales.example.com",
      },
      {
        id: "persona-creative-es-link-instagram",
        platform: "instagram",
        url: "instagram.com/valentina.morales.studio",
      },
    ],
  },
  sections: [
    {
      id: "persona-creative-es-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "persona-creative-es-summary-1",
          fields: {
            body: prose(
              p(
                t("Diseñadora de marca con "),
                b("9 años"),
                t(
                  " de experiencia en identidades, sistemas editoriales y campañas de lanzamiento para clientes de consumo y del sector cultural. Reconocida por convertir un brief difuso en una ",
                ),
                i("voz visual clara"),
                t(
                  " que los equipos pueden aplicar sin tener a un diseñador en la sala. Sólida en tipografía, dirección de arte y estrategia a partir de talleres.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-es-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "persona-creative-es-experience-1",
          fields: {
            title: plain("Diseñadora de marca sénior"),
            company: plain("Estudio Río de la Plata"),
            location: plain("Buenos Aires"),
            companyContext: plain(
              "Estudio de branding independiente con 24 diseñadores y estrategas",
            ),
            website: plain("estudioriodelaplata.example.com"),
            startDate: plain("Feb 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Liderazgo de proyectos de identidad, desde el descubrimiento hasta el manual de marca, para ",
                  ),
                  b("12 clientes"),
                  t(
                    " al año, desde startups gastronómicas hasta museos regionales.",
                  ),
                ),
                li(
                  t(
                    "Rediseño de la plantilla de manual de marca del estudio, con una reducción del tiempo de entrega del ",
                  ),
                  b("35%"),
                  t(" y de cuatro a dos rondas de revisiones del cliente."),
                ),
                li(
                  t(
                    "Dirección de arte de una campaña de temporada para una marca de bebidas que alcanzó a ",
                  ),
                  b("2,4 millones"),
                  t(" de personas y aumentó las ventas en góndola un "),
                  b("18%"),
                  t("."),
                ),
                li(
                  t(
                    "Conducción de talleres de dos días de naming y posicionamiento con fundadores, y redacción de la presentación de estrategia posterior.",
                  ),
                ),
                li(
                  t(
                    "Mentoría de tres diseñadores junior y revisión de todas las decisiones de tipografía y color antes de presentarlas al cliente.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-es-experience-2",
          fields: {
            title: plain("Diseñadora de marca"),
            company: plain("Agencia Palermo"),
            location: plain("Córdoba"),
            companyContext: plain(""),
            website: plain("agenciapalermo.example.com"),
            startDate: plain("Jun 2018"),
            endDate: plain("Jan 2021"),
            description: prose(
              ul(
                li(
                  t("Diseño de sistemas visuales para más de "),
                  b("20"),
                  t(
                    " marcas de comercio y hotelería, con logotipos, packaging y señalética.",
                  ),
                ),
                li(
                  t(
                    "Creación de un sistema de packaging modular para una marca de té que redujo los costos de impresión un ",
                  ),
                  b("22%"),
                  t(" en "),
                  b("14 SKUs"),
                  t("."),
                ),
                li(
                  t(
                    "Trabajo conjunto con redactores en los documentos de tono de voz que usan los equipos de ventas y atención.",
                  ),
                ),
                li(
                  t("Presentación semanal de propuestas a clientes, con "),
                  b("7 de 9"),
                  t(" concursos ganados en mi último año."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-es-experience-3",
          fields: {
            title: plain("Diseñadora gráfica junior"),
            company: plain("Editorial La Rosa"),
            location: plain("Rosario"),
            companyContext: plain(""),
            website: plain("editoriallarosa.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("May 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Maquetación de libros, afiches y una revista trimestral en InDesign para una editorial independiente.",
                  ),
                ),
                li(
                  t(
                    "Preparación de archivos listos para imprenta y revisión de más de ",
                  ),
                  b("60"),
                  t(" títulos sin errores de reimpresión."),
                ),
                li(
                  t(
                    "Rediseño de la grilla de la revista, que elevó las suscripciones un ",
                  ),
                  b("12%"),
                  t(" en su primer año."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-es-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "persona-creative-es-education-1",
          fields: {
            institution: plain("Universidad de Buenos Aires"),
            degree: plain("Licenciatura en Diseño Gráfico"),
            location: plain("Buenos Aires"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("Egresada con honores. Tesis sobre "),
                i("señalética para museos pequeños"),
                t(". Ayudante del taller de tipografía."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-es-education-2",
          fields: {
            institution: plain("Taller de Tipografía del Sur"),
            degree: plain("Certificado de tipografía avanzada"),
            location: plain("Buenos Aires"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Curso a tiempo parcial de diseño de tipografías, lettering y fuentes variables.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-es-projects",
      type: "projects",
      title: "Proyectos",
      entries: [
        {
          id: "persona-creative-es-projects-1",
          fields: {
            title: plain("Rebranding de Café del Puerto"),
            company: plain("Diseñadora principal"),
            website: plain("valentinamorales.example.com/cafe-del-puerto"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("Renovación de la identidad, el packaging y "),
                  b("6"),
                  t(" locales de una tostadora regional."),
                ),
                li(
                  t("Aumento del "),
                  b("27%"),
                  t(
                    " en el tráfico de clientes en el trimestre posterior al lanzamiento.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-es-projects-2",
          fields: {
            title: plain("Serie de afiches Puertas Abiertas"),
            company: plain("Directora de arte"),
            website: plain("valentinamorales.example.com/puertas-abiertas"),
            startDate: plain("2020"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Dirección de una serie anual de afiches para un colectivo de ",
                  ),
                  b("40 estudios"),
                  t(" de arte, impresa en dos tintas."),
                ),
                li(
                  t("Serie completa en "),
                  link(
                    "valentinamorales.example.com",
                    "https://valentinamorales.example.com/puertas-abiertas",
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
      id: "persona-creative-es-awards",
      type: "custom",
      variant: "list",
      title: "Premios",
      entries: [
        {
          id: "persona-creative-es-awards-1",
          fields: {
            title: plain("Premio de Oro, diseño de packaging"),
            subtitle: plain("Premios de Diseño del Cono Sur"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Por el sistema de Café del Puerto, elegido entre "),
                b("310"),
                t(" candidaturas."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-es-awards-2",
          fields: {
            title: plain("Diseñadora emergente del año"),
            subtitle: plain("Gremio Creativo de Buenos Aires"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            description: prose(
              p(
                t(
                  "Reconocimiento por la línea de packaging de té de la Agencia Palermo.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-es-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-es-skills-1",
          fields: { name: plain("Identidad de marca"), level: plain("Expert") },
        },
        {
          id: "persona-creative-es-skills-2",
          fields: { name: plain("Tipografía"), level: plain("Expert") },
        },
        {
          id: "persona-creative-es-skills-3",
          fields: {
            name: plain("Dirección de arte"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-es-skills-4",
          fields: {
            name: plain("Diseño de packaging"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-es-skills-5",
          fields: { name: plain("Adobe Illustrator"), level: plain("Expert") },
        },
        {
          id: "persona-creative-es-skills-6",
          fields: { name: plain("Adobe InDesign"), level: plain("Expert") },
        },
        {
          id: "persona-creative-es-skills-7",
          fields: { name: plain("Figma"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-es-skills-8",
          fields: {
            name: plain("Nociones de motion (After Effects)"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-creative-es-skills-9",
          fields: {
            name: plain("Facilitación de talleres"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-es-skills-10",
          fields: {
            name: plain("Colaboración con redactores"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-creative-es-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-es-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "persona-creative-es-languages-2",
          fields: { name: plain("Inglés"), level: plain("Professional") },
        },
        {
          id: "persona-creative-es-languages-3",
          fields: { name: plain("Alemán"), level: plain("Basic") },
        },
      ],
    },
  ],
};
