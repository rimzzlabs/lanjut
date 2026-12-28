import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Currículum de ejemplo: Mateo Gutiérrez, profesor de matemática de enseñanza media (Santiago, Chile). */
export const PERSONA_EDUCATION_ES: Resume = {
  id: "persona-education-es",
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
      firstName: plain("Mateo"),
      lastName: plain("Gutiérrez"),
      jobTitle: plain("Profesor de matemática"),
      email: plain("mateo.gutierrez@example.com"),
      phone: plain("+56912345678"),
      city: plain("Santiago"),
      province: plain("Región Metropolitana"),
      country: plain("Chile"),
    },
    links: [
      {
        id: "persona-education-es-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/mateogutierrez",
      },
      {
        id: "persona-education-es-link-youtube",
        platform: "youtube",
        url: "youtube.com/@matematicaconmateo",
      },
    ],
  },
  sections: [
    {
      id: "persona-education-es-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "persona-education-es-summary-1",
          fields: {
            body: prose(
              p(
                t("Profesor de matemática de enseñanza media con "),
                b("9 años"),
                t(
                  " de experiencia en aula, de 7.º básico a 4.º medio, incluido el electivo de matemática de profundización. Reconocido por sus ",
                ),
                i("explicaciones claras"),
                t(
                  " y una planificación basada en datos que mejora los resultados: sus cursos superaron las metas de aprendizaje seis años seguidos. Con soltura para dirigir un departamento, acompañar a profesores en formación y crear material de repaso que los estudiantes realmente usan.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-es-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "persona-education-es-experience-1",
          fields: {
            title: plain("Jefe del Departamento de Matemática"),
            company: plain("Colegio Los Aromos"),
            location: plain("Santiago, Chile"),
            companyContext: plain("Colegio mixto con 1.150 estudiantes"),
            website: plain("colegiolosaromos.example.com"),
            startDate: plain("Sep 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Dirección de un departamento de "),
                  b("9 profesores"),
                  t(" y definición del currículo de matemática para "),
                  b("1.150 estudiantes"),
                  t(" de 7.º básico a 4.º medio."),
                ),
                li(
                  t(
                    "Aumento del porcentaje de estudiantes de 2.º medio en nivel adecuado en el SIMCE de matemática de ",
                  ),
                  b("61 %"),
                  t(" a "),
                  b("78 %"),
                  t(" en tres años."),
                ),
                li(
                  t(
                    "Implementación de quizzes trimestrales de bajo impacto y análisis de brechas, que redujeron en ",
                  ),
                  b("11 puntos"),
                  t(" la brecha de logro de los estudiantes prioritarios."),
                ),
                li(
                  t(
                    "Creación del electivo de matemática de profundización, con ",
                  ),
                  b("24 estudiantes"),
                  t(" inscritos en los dos primeros años y todos aprobados."),
                ),
                li(
                  t(
                    "Tutoría de profesores principiantes y planificación semanal del departamento, con una retención del equipo de ",
                  ),
                  b("100 %"),
                  t(" en dos años."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-es-experience-2",
          fields: {
            title: plain("Profesor de matemática"),
            company: plain("Liceo Bicentenario Providencia"),
            location: plain("Providencia, Chile"),
            companyContext: plain(""),
            website: plain("liceoprovidencia.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Aug 2021"),
            description: prose(
              ul(
                li(
                  t(
                    "Clases de matemática en 1.º a 4.º medio en cinco cursos de hasta ",
                  ),
                  b("30 estudiantes"),
                  t(
                    ", con puntajes de valor agregado por sobre el promedio nacional cada año.",
                  ),
                ),
                li(
                  t("Elaboración de un banco de más de "),
                  b("400"),
                  t(
                    " guías y pautas de resolución, hoy usado en las tres escuelas básicas asociadas al liceo.",
                  ),
                ),
                li(
                  t(
                    "Taller semanal de reforzamiento después de clases que ayudó al ",
                  ),
                  b("85 %"),
                  t(" de los asistentes a subir al menos un punto de nota."),
                ),
                li(
                  t("Grabación de videos breves para el canal "),
                  link(
                    "Matemática con Mateo",
                    "https://youtube.com/@matematicaconmateo",
                  ),
                  t(", con más de 40.000 visualizaciones."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-es-experience-3",
          fields: {
            title: plain("Profesor de matemática principiante"),
            company: plain("Colegio Santa Teresa de Ávila"),
            location: plain("Ñuñoa, Chile"),
            companyContext: plain(""),
            website: plain("colegiosantateresa.example.com"),
            startDate: plain("Mar 2015"),
            endDate: plain("Aug 2017"),
            description: prose(
              ul(
                li(
                  t(
                    "Programa de inducción completado con todas las observaciones de aula evaluadas como destacadas o competentes.",
                  ),
                ),
                li(
                  t("Clases de 7.º básico a 2.º medio y mejora de "),
                  b("9 %"),
                  t(
                    " en el puntaje promedio de las pruebas finales de mis 8.º básicos.",
                  ),
                ),
                li(
                  t(
                    "Coordinación de la participación en las Olimpiadas de Matemática, que duplicó la inscripción a ",
                  ),
                  b("140 estudiantes"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-es-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "persona-education-es-education-1",
          fields: {
            institution: plain("Pontificia Universidad Católica de Chile"),
            degree: plain("Magíster en Educación Matemática"),
            location: plain("Santiago, Chile"),
            startDate: plain("2014"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Graduado con distinción máxima. Prácticas en dos liceos municipales y un proyecto de investigación sobre la práctica de recuperación en 2.º medio.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-es-education-2",
          fields: {
            institution: plain("Pontificia Universidad Católica de Chile"),
            degree: plain("Licenciatura en Matemática"),
            location: plain("Santiago, Chile"),
            startDate: plain("2011"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "Graduado con distinción máxima. Tesis final sobre teoría de grafos y su uso en la elaboración de horarios.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-es-certifications",
      type: "certifications",
      title: "Certificaciones",
      entries: [
        {
          id: "persona-education-es-certifications-1",
          fields: {
            name: plain("Título de Profesor de Educación Media en Matemática"),
            issuer: plain("Ministerio de Educación de Chile"),
            url: plain("mineduc.example.com/titulo-docente"),
          },
        },
        {
          id: "persona-education-es-certifications-2",
          fields: {
            name: plain(
              "Curso de convivencia escolar y protección de la infancia",
            ),
            issuer: plain("Fundación Educación Región Metropolitana"),
            url: plain("fundacioneducacion.example.com/convivencia"),
          },
        },
        {
          id: "persona-education-es-certifications-3",
          fields: {
            name: plain("Diplomado en Liderazgo Escolar Intermedio"),
            issuer: plain("Centro de Desarrollo Docente"),
            url: plain("desarrollodocente.example.com/diplomado"),
          },
        },
      ],
    },
    {
      id: "persona-education-es-organizations",
      type: "organizations",
      title: "Organizaciones",
      entries: [
        {
          id: "persona-education-es-organizations-1",
          fields: {
            role: plain("Entrenador"),
            organization: plain(
              "Equipo de Olimpiadas de Matemática de Santiago",
            ),
            startDate: plain("Jan 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Entrenamiento de un grupo de "),
                  b("16 estudiantes"),
                  t(
                    " que quedó entre los tres primeros de la región cuatro años consecutivos.",
                  ),
                ),
                li(
                  t(
                    "Redacción de las guías semanales de problemas y organización de ensayos mensuales.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-es-organizations-2",
          fields: {
            role: plain("Tutor voluntario"),
            organization: plain("Reforzamiento Escolar Barrio Yungay"),
            startDate: plain("2015"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("Tutoría de "),
                  b("12 estudiantes"),
                  t(" cada semestre en matemática y técnicas de estudio."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-es-training",
      type: "custom",
      title: "Formación impartida",
      variant: "list",
      entries: [
        {
          id: "persona-education-es-training-1",
          fields: {
            title: plain("Práctica de recuperación en la clase de matemática"),
            subtitle: plain("Centro de Perfeccionamiento Docente de Santiago"),
            startDate: plain("Mar 2024"),
            endDate: plain("Mar 2024"),
            description: prose(
              ul(
                li(
                  t("Taller de media jornada para "),
                  b("60 profesores"),
                  t(", evaluado con 4,8 sobre 5 por los asistentes."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-es-training-2",
          fields: {
            title: plain("Tutoría para profesores principiantes"),
            subtitle: plain("Colegio Los Aromos"),
            startDate: plain("Sep 2022"),
            endDate: plain("Jul 2024"),
            description: prose(
              ul(
                li(
                  t("Programa de "),
                  b("12 sesiones"),
                  t(" para 7 profesores en formación y principiantes."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-es-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-es-skills-1",
          fields: {
            name: plain("Diseño curricular"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-es-skills-2",
          fields: {
            name: plain("Matemática de enseñanza media y PAES"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-es-skills-3",
          fields: {
            name: plain("Evaluación y análisis de datos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-es-skills-4",
          fields: {
            name: plain("Gestión del aula"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-es-skills-5",
          fields: {
            name: plain("Diversificación de la enseñanza e inclusión"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-es-skills-6",
          fields: {
            name: plain("Tutoría de profesores"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-es-skills-7",
          fields: {
            name: plain("GeoGebra y Desmos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-es-skills-8",
          fields: {
            name: plain("Microsoft Excel"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-es-skills-9",
          fields: {
            name: plain("Producción de clases en video"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-es-skills-10",
          fields: {
            name: plain("Comunicación con apoderados"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-education-es-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-es-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "persona-education-es-languages-2",
          fields: { name: plain("Inglés"), level: plain("Intermediate") },
        },
        {
          id: "persona-education-es-languages-3",
          fields: { name: plain("Francés"), level: plain("Basic") },
        },
      ],
    },
  ],
};
