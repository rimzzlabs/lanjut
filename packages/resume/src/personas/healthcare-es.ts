import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Currículum de ejemplo: Carmen Navarro, enfermera de cuidados intensivos (Sevilla, España). */
export const PERSONA_HEALTHCARE_ES: Resume = {
  id: "persona-healthcare-es",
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
      firstName: plain("Carmen"),
      lastName: plain("Navarro"),
      jobTitle: plain("Enfermera de cuidados intensivos"),
      email: plain("carmen.navarro@example.com"),
      phone: plain("+34612345142"),
      city: plain("Sevilla"),
      province: plain("Sevilla"),
      country: plain("España"),
    },
    links: [
      {
        id: "persona-healthcare-es-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/carmennavarroenf",
      },
    ],
  },
  sections: [
    {
      id: "persona-healthcare-es-summary",
      type: "summary",
      title: "Perfil",
      entries: [
        {
          id: "persona-healthcare-es-summary-1",
          fields: {
            body: prose(
              p(
                t("Enfermera con "),
                b("7 años"),
                t(
                  " de experiencia asistencial en cuidados intensivos médicos y quirúrgicos. Domina el manejo de la ventilación mecánica, las perfusiones vasoactivas y la respuesta rápida, con un historial constante de ",
                ),
                i("cuidados seguros y serenos"),
                t(
                  " bajo presión. Tutoriza a enfermeras recién graduadas y lidera proyectos de la unidad que reducen las infecciones asociadas a la atención sanitaria.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-es-experience",
      type: "experience",
      title: "Experiencia",
      entries: [
        {
          id: "persona-healthcare-es-experience-1",
          fields: {
            title: plain("Supervisora de turno, UCI médica"),
            company: plain("Hospital Regional del Guadalquivir"),
            location: plain("Sevilla, España"),
            companyContext: plain(
              "Hospital de referencia en trauma grave con 640 camas",
            ),
            website: plain("hospitalguadalquivir.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Dirijo un equipo de "),
                  b("12 enfermeras"),
                  t(
                    " por turno en una unidad de 24 camas y asigno a los pacientes según su gravedad y la combinación de competencias.",
                  ),
                ),
                li(
                  t(
                    "Colideré un paquete de medidas para el cuidado de catéteres que redujo las infecciones de catéter central un ",
                  ),
                  b("38 %"),
                  t(" en 12 meses, de 1,6 a 1,0 por 1.000 días de catéter."),
                ),
                li(
                  t(
                    "Atiendo las llamadas de respuesta rápida y de parada, con un registro del equipo de ",
                  ),
                  b("94 %"),
                  t(
                    " de recuperación de la circulación en paradas presenciadas.",
                  ),
                ),
                li(
                  t("Tutorizo a "),
                  b("9 enfermeras recién graduadas"),
                  t(
                    " y las 9 superaron la evaluación de competencias de 12 semanas.",
                  ),
                ),
                li(
                  t(
                    "Enseño a las familias a interpretar los monitores y los planes de cuidados, y subí la satisfacción familiar de la unidad de 82 a ",
                  ),
                  b("91"),
                  t("."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-es-experience-2",
          fields: {
            title: plain("Enfermera, UCI quirúrgica"),
            company: plain("Hospital Universitario Hispalense"),
            location: plain("Sevilla, España"),
            companyContext: plain("Hospital universitario con 520 camas"),
            website: plain("hospitalhispalense.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Atendí a "),
                  b("2 pacientes críticos"),
                  t(
                    " por turno tras cirugía cardiaca, torácica y de trasplante, con terapia renal continua y soporte ECMO.",
                  ),
                ),
                li(
                  t(
                    "Me incorporé al equipo de refuerzo durante la pandemia y manejé hasta ",
                  ),
                  b("6 pacientes ventilados en prono"),
                  t(" por turno junto con los fisioterapeutas respiratorios."),
                ),
                li(
                  t(
                    "Elaboré una lista de verificación de dolor y sedación que acortó el tiempo medio de ventilación en ",
                  ),
                  b("1,4 días"),
                  t("."),
                ),
                li(
                  t(
                    "Registré en la historia clínica electrónica con menos de un 2 % de errores en las auditorías durante 4 trimestres.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-es-experience-3",
          fields: {
            title: plain("Enfermera, planta de medicina y cirugía"),
            company: plain("Hospital Comunitario de Nervión"),
            location: plain("Sevilla, España"),
            companyContext: plain("Hospital comunitario con 210 camas"),
            website: plain("hospitalnervion.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("Gestioné una carga de "),
                  b("5 a 6 pacientes"),
                  t(
                    " en una planta de 32 camas, con más de un 98 % de administración de medicación en hora.",
                  ),
                ),
                li(
                  t(
                    "Puse en marcha rondas de movilización precoz que redujeron las caídas de pacientes un ",
                  ),
                  b("27 %"),
                  t(" en el primer año."),
                ),
                li(
                  t(
                    "Expliqué los planes de alta a pacientes y cuidadores, y reduje un ",
                  ),
                  b("11 %"),
                  t(" los reingresos a 30 días en la unidad."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-es-internship",
      type: "internship",
      title: "Prácticas clínicas",
      entries: [
        {
          id: "persona-healthcare-es-internship-1",
          fields: {
            title: plain(
              "Estudiante de Enfermería, prácticas en cuidados críticos",
            ),
            company: plain("Hospital Regional del Guadalquivir"),
            location: plain("Sevilla, España"),
            companyContext: plain("Hospital de referencia en trauma grave"),
            website: plain("hospitalguadalquivir.example.com"),
            startDate: plain("Jan 2017"),
            endDate: plain("May 2017"),
            description: prose(
              ul(
                li(
                  t("Completé "),
                  b("180 horas supervisadas"),
                  t(
                    " en la UCI cardiaca, con cuidados a pacientes posoperados bajo la guía de una tutora.",
                  ),
                ),
                li(
                  t(
                    "Presenté un caso clínico sobre prevención del delirio que la unidad añadió a su dosier de acogida.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-es-internship-2",
          fields: {
            title: plain("Estudiante de Enfermería, rotación en urgencias"),
            company: plain("Hospital Comunitario de Nervión"),
            location: plain("Sevilla, España"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Sep 2016"),
            endDate: plain("Dec 2016"),
            description: prose(
              ul(
                li(
                  t("Practiqué triaje y cuidado de heridas durante "),
                  b("120 horas supervisadas"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-es-organizations",
      type: "organizations",
      title: "Voluntariado",
      entries: [
        {
          id: "persona-healthcare-es-organizations-1",
          fields: {
            role: plain("Enfermera voluntaria"),
            organization: plain("Jornada de Salud Comunitaria de Triana"),
            startDate: plain("Apr 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Organizo cada primavera cribados gratuitos de tensión arterial y glucosa para unos ",
                  ),
                  b("300 vecinos"),
                  t("."),
                ),
                li(
                  t(
                    "Derivo a los vecinos con valores altos a centros de salud de su zona.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-es-organizations-2",
          fields: {
            role: plain("Instructora, Día de la RCP comunitaria"),
            organization: plain("Colegio de Enfermería de Sevilla"),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Formé a más de "),
                  b("400 personas"),
                  t(
                    " en reanimación cardiopulmonar básica y uso del desfibrilador externo automatizado.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-es-education",
      type: "education",
      title: "Educación",
      entries: [
        {
          id: "persona-healthcare-es-education-1",
          fields: {
            institution: plain("Universidad de Sevilla"),
            degree: plain("Máster en Enfermería, especialidad en docencia"),
            location: plain("Sevilla, España"),
            startDate: plain("2021"),
            endDate: plain("2023"),
            details: prose(
              p(
                t(
                  "Programa a tiempo parcial cursado mientras trabajaba a jornada completa. Trabajo final: un currículo de simulación para enfermeras nuevas en la UCI, que hoy usan dos hospitales. Consulta la ",
                ),
                link("página del programa", "https://us.example.com/master"),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-es-education-2",
          fields: {
            institution: plain(
              "Universidad de Granada, Facultad de Ciencias de la Salud",
            ),
            degree: plain("Grado en Enfermería"),
            location: plain("Granada, España"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Graduada con matrícula de honor (nota media 9,1 sobre 10). Miembro de la asociación de estudiantes de Enfermería.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-es-certifications",
      type: "certifications",
      title: "Certificaciones",
      entries: [
        {
          id: "persona-healthcare-es-certifications-1",
          fields: {
            name: plain("Colegiación profesional, enfermera en Sevilla"),
            issuer: plain("Ilustre Colegio Oficial de Enfermería de Sevilla"),
            url: plain("enfermeriasevilla.example.com/verificar"),
          },
        },
        {
          id: "persona-healthcare-es-certifications-2",
          fields: {
            name: plain("Experta en Enfermería de Cuidados Críticos"),
            issuer: plain(
              "Sociedad Española de Enfermería Intensiva y Unidades Coronarias",
            ),
            url: plain("seeiuc.example.com/certificacion"),
          },
        },
        {
          id: "persona-healthcare-es-certifications-3",
          fields: {
            name: plain("Soporte Vital Avanzado (SVA)"),
            issuer: plain("Consejo Español de Resucitación Cardiopulmonar"),
            url: plain("cercp.example.com/sva"),
          },
        },
        {
          id: "persona-healthcare-es-certifications-4",
          fields: {
            name: plain("Soporte Vital Básico y DEA"),
            issuer: plain("Consejo Español de Resucitación Cardiopulmonar"),
            url: plain("cercp.example.com/svb"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-es-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-es-skills-1",
          fields: {
            name: plain("Manejo de la ventilación mecánica"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-es-skills-2",
          fields: {
            name: plain("Monitorización hemodinámica"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-es-skills-3",
          fields: {
            name: plain("Perfusiones vasoactivas y de sedación"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-es-skills-4",
          fields: {
            name: plain("Terapia renal continua"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-es-skills-5",
          fields: {
            name: plain("Cuidados de ECMO a pie de cama"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-es-skills-6",
          fields: {
            name: plain("Respuesta rápida y paradas cardiacas"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-es-skills-7",
          fields: {
            name: plain("Historia clínica electrónica (Diraya)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-es-skills-8",
          fields: {
            name: plain("Educación a pacientes y familias"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-es-skills-9",
          fields: {
            name: plain("Tutoría y liderazgo de unidad"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-es-skills-10",
          fields: {
            name: plain("Paquetes de prevención de infecciones"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-es-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-es-languages-1",
          fields: { name: plain("Español"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-es-languages-2",
          fields: { name: plain("Inglés"), level: plain("Professional") },
        },
        {
          id: "persona-healthcare-es-languages-3",
          fields: {
            name: plain("Lengua de signos española"),
            level: plain("Basic"),
          },
        },
      ],
    },
  ],
};
