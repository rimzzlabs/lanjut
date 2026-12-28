import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Persona en español: Dr. Javier Castillo, investigador posdoctoral en ciencias ambientales (Salamanca). */
export const PERSONA_ACADEMIC_ES: Resume = {
  id: "persona-academic-es",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "es",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Javier"),
      lastName: plain("Castillo"),
      jobTitle: plain("Investigador posdoctoral en ciencias ambientales"),
      email: plain("javier.castillo@example.com"),
      phone: plain("+34612345098"),
      city: plain("Salamanca"),
      province: plain("Salamanca"),
      country: plain("España"),
    },
    links: [
      {
        id: "persona-academic-es-link-orcid",
        platform: "orcid",
        url: "orcid.org/0000-0002-4417-0583",
      },
      {
        id: "persona-academic-es-link-scholar",
        platform: "scholar",
        url: "scholar.google.com/citations?user=jcastillo",
      },
      {
        id: "persona-academic-es-link-website",
        platform: "website",
        url: "javiercastillo.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-academic-es-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "persona-academic-es-summary-1",
          fields: {
            body: prose(
              p(
                t("Científico ambiental con "),
                b("6 años"),
                t(" de investigación sobre el "),
                b("ciclo del nitrógeno en cuencas"),
                t(
                  " y los efectos de los incendios forestales en la calidad del agua de los arroyos. Autor de ",
                ),
                b("11 artículos con revisión por pares"),
                t(", con especial interés en el "),
                i("muestreo de campo a gran escala"),
                t(
                  " y en los flujos de datos reproducibles con R y Python. Con experiencia en dirigir pequeños equipos de campo, conseguir financiación y tutorizar a estudiantes de posgrado.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-es-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "persona-academic-es-experience-1",
          fields: {
            title: plain("Investigador posdoctoral"),
            company: plain("Instituto Castellano de Investigación del Agua"),
            location: plain("Salamanca, España"),
            companyContext: plain(
              "Instituto independiente que estudia las cuencas fluviales del Duero",
            ),
            website: plain("icia.example.com"),
            startDate: plain("Sep 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Dirijo un estudio de "),
                  b("3 años"),
                  t(" sobre la exportación de nitratos tras incendios en "),
                  b("24 cuencas de cabecera"),
                  t(", con un equipo de 2 técnicos y 4 estudiantes."),
                ),
                li(
                  t("Construí una red de sensores de "),
                  b("60 registradores"),
                  t(
                    " que mide la química del agua cada 15 minutos y redujo las salidas de muestreo manual un ",
                  ),
                  b("45 %"),
                  t("."),
                ),
                li(
                  t("Desarrollé un "),
                  link(
                    "paquete de R para limpiar datos de arroyos",
                    "https://github.com/jcastillo/arroyolimpio",
                  ),
                  t(" de código abierto, que ya usan "),
                  b("9 grupos de investigación"),
                  t("."),
                ),
                li(
                  t("Conseguí "),
                  b("280.000 €"),
                  t(
                    " de financiación adicional como investigador colaborador en dos propuestas de proyectos.",
                  ),
                ),
                li(
                  t("Superviso a "),
                  b("5 estudiantes de posgrado"),
                  t(
                    " e imparto cada año un taller de métodos de campo para 18 participantes.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-experience-2",
          fields: {
            title: plain("Investigador predoctoral"),
            company: plain(
              "Universidad de Salamanca, Departamento de Ecología y Ciencias Ambientales",
            ),
            location: plain("Salamanca, España"),
            companyContext: plain(""),
            website: plain("usal.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("Aug 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Estudié la retención de nitrógeno en humedales restaurados en ",
                  ),
                  b("12 sitios"),
                  t(" durante "),
                  b("4 temporadas de crecimiento"),
                  t("."),
                ),
                li(
                  t("Analicé más de "),
                  b("8.000 muestras de agua"),
                  t(
                    " con cromatografía iónica y reduje el tiempo de procesamiento de datos de 3 días a ",
                  ),
                  b("6 horas"),
                  t(" con un flujo automatizado."),
                ),
                li(
                  t("Presenté los resultados en "),
                  b("7 congresos nacionales"),
                  t(
                    " y gané el premio a la mejor comunicación de estudiantes en 2021.",
                  ),
                ),
                li(
                  t("Formé a "),
                  b("10 estudiantes de grado"),
                  t(
                    " como ayudantes de campo en muestreo y seguridad en el laboratorio.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-experience-3",
          fields: {
            title: plain("Técnico de investigación"),
            company: plain("Laboratorio de Ecología de los Arribes"),
            location: plain("Zamora, España"),
            companyContext: plain(""),
            website: plain("ecologiaarribes.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Jul 2017"),
            description: prose(
              ul(
                li(
                  t("Realicé controles mensuales de la calidad del agua en "),
                  b("15 embalses y lagunas"),
                  t(" y mantuve al día una base de datos de seguimiento de "),
                  b("10 años"),
                  t("."),
                ),
                li(
                  t("Reduje un "),
                  b("60 %"),
                  t(
                    " los errores de etiquetado de muestras con botellas con código de barras y un registro compartido.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-es-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "persona-academic-es-education-1",
          fields: {
            institution: plain("Universidad de Salamanca"),
            degree: plain("Doctorado en Ciencias Ambientales"),
            location: plain("Salamanca, España"),
            startDate: plain("2017"),
            endDate: plain("2022"),
            details: prose(
              p(
                t("Tesis: "),
                i(
                  "Retención de nitrógeno en humedales restaurados bajo un régimen de lluvias cambiante",
                ),
                t(
                  ". Director: Prof. Daniel Ortega. Financiado con un contrato predoctoral nacional.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-education-2",
          fields: {
            institution: plain("Universidad de León"),
            degree: plain("Máster en Ecología"),
            location: plain("León, España"),
            startDate: plain("2013"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Trabajo de fin de máster sobre la carga de fósforo en lagunas de pequeño tamaño. Sobresaliente.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-education-3",
          fields: {
            institution: plain("Universidad de León"),
            degree: plain("Grado en Biología Ambiental"),
            location: plain("León, España"),
            startDate: plain("2009"),
            endDate: plain("2013"),
            details: prose(
              p(
                t(
                  "Graduado con matrícula de honor (nota media 9,4 sobre 10). Investigación de grado en el laboratorio de ecología acuática.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-es-publications",
      type: "custom",
      title: "Publicaciones",
      variant: "list",
      entries: [
        {
          id: "persona-academic-es-publications-1",
          fields: {
            title: plain(
              "Efectos de los incendios forestales en la exportación de nitratos de arroyos de cabecera",
            ),
            subtitle: plain("Revista de Hidrología y Biogeoquímica"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("Primer autor. Citado "), b("38 veces"), t(".")),
            ),
          },
        },
        {
          id: "persona-academic-es-publications-2",
          fields: {
            title: plain(
              "Redes de sensores para la química continua de arroyos: lecciones de tres temporadas de campo",
            ),
            subtitle: plain("Métodos y Monitorización Ambiental"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Coautor junto con 6 colaboradores. Consulta el "),
                link(
                  "conjunto de datos abierto",
                  "https://example.com/data/arroyos",
                ),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-publications-3",
          fields: {
            title: plain(
              "Retención de nitrógeno en humedales restaurados bajo lluvias variables",
            ),
            subtitle: plain("Cartas de Restauración Ecológica"),
            startDate: plain("2022"),
            endDate: plain("2022"),
            description: prose(
              p(t("Primer autor. Basado en la tesis doctoral.")),
            ),
          },
        },
        {
          id: "persona-academic-es-publications-4",
          fields: {
            title: plain("Carga de fósforo en lagunas pequeñas de montaña"),
            subtitle: plain("Revista de Ciencias del Agua Dulce"),
            startDate: plain("2016"),
            endDate: plain("2016"),
            description: prose(
              p(t("Segundo autor, a partir del trabajo de fin de máster.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-es-grants",
      type: "custom",
      title: "Ayudas y premios",
      variant: "list",
      entries: [
        {
          id: "persona-academic-es-grants-1",
          fields: {
            title: plain("Ayuda para investigadores jóvenes"),
            subtitle: plain("Fundación Nacional de Ciencias Ambientales"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(
                b("160.000 €"),
                t(
                  " durante 3 años para el estudio de la calidad del agua tras los incendios.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-grants-2",
          fields: {
            title: plain("Mejor comunicación de estudiantes"),
            subtitle: plain(
              "Congreso anual de la Sociedad de Ciencias Acuáticas",
            ),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              p(
                t("Elegida entre "),
                b("140"),
                t(" presentaciones de estudiantes."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-grants-3",
          fields: {
            title: plain("Contrato predoctoral de formación de investigadores"),
            subtitle: plain("Consejo Nacional de Ciencia"),
            startDate: plain("2018"),
            endDate: plain("2018"),
            description: prose(
              p(
                t("Tres años de financiación completa para la tesis doctoral."),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-es-organizations",
      type: "organizations",
      title: "Docencia y servicio",
      entries: [
        {
          id: "persona-academic-es-organizations-1",
          fields: {
            role: plain("Revisor de artículos"),
            organization: plain("Revista de Hidrología y Biogeoquímica"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Revisé "),
                  b("14 manuscritos"),
                  t(" sobre química de arroyos y modelización de cuencas."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-es-organizations-2",
          fields: {
            role: plain("Profesor ayudante de prácticas"),
            organization: plain(
              "Universidad de Salamanca, Introducción al análisis de datos ambientales",
            ),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Impartí prácticas de R para "),
                  b("60 estudiantes"),
                  t(" al año y reescribí los ejercicios del curso."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-es-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-es-skills-1",
          fields: { name: plain("R y tidyverse"), level: plain("Expert") },
        },
        {
          id: "persona-academic-es-skills-2",
          fields: {
            name: plain("Python (pandas, scikit-learn)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-es-skills-3",
          fields: {
            name: plain("Modelización estadística"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-es-skills-4",
          fields: {
            name: plain("Hidroquímica y análisis de laboratorio"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-es-skills-5",
          fields: {
            name: plain("SIG (QGIS, ArcGIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-es-skills-6",
          fields: {
            name: plain("Redes de sensores e instrumentación de campo"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-es-skills-7",
          fields: {
            name: plain("Redacción de proyectos de investigación"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-es-skills-8",
          fields: {
            name: plain("Redacción científica"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-es-skills-9",
          fields: {
            name: plain("Investigación reproducible (Git, Quarto)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-es-skills-10",
          fields: {
            name: plain("Tutoría de estudiantes"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-academic-es-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-es-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "persona-academic-es-languages-2",
          fields: { name: plain("Inglés"), level: plain("Professional") },
        },
        {
          id: "persona-academic-es-languages-3",
          fields: { name: plain("Alemán"), level: plain("Basic") },
        },
      ],
    },
  ],
};
