import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemplo de saúde em português do Brasil: Juliana Carvalho, enfermeira de terapia intensiva em Porto Alegre. */
export const PERSONA_HEALTHCARE_PT: Resume = {
  id: "persona-healthcare-pt",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled résumé",
  templateId: "awal",
  language: "pt",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Juliana"),
      lastName: plain("Carvalho"),
      jobTitle: plain("Enfermeira de terapia intensiva"),
      email: plain("juliana.carvalho@example.com"),
      phone: plain("+5551912345142"),
      city: plain("Porto Alegre"),
      province: plain("RS"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "persona-healthcare-pt-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/julianacarvalhoenf",
      },
    ],
  },
  sections: [
    {
      id: "persona-healthcare-pt-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "persona-healthcare-pt-summary-1",
          fields: {
            body: prose(
              p(
                t("Enfermeira com "),
                b("7 anos"),
                t(
                  " de assistência direta em terapia intensiva clínica e cirúrgica. Experiente em ventilação mecânica, drogas vasoativas e atendimento de parada cardiorrespiratória, com histórico constante de ",
                ),
                i("cuidado seguro e sereno"),
                t(
                  " sob pressão. Acompanha enfermeiros recém-formados e lidera projetos da unidade que reduzem infecções relacionadas à assistência.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-pt-experience",
      type: "experience",
      title: "Experiência",
      entries: [
        {
          id: "persona-healthcare-pt-experience-1",
          fields: {
            title: plain("Enfermeira coordenadora, UTI clínica"),
            company: plain("Hospital Central do Sul"),
            location: plain("Porto Alegre, RS"),
            companyContext: plain(
              "Hospital de trauma de referência com 640 leitos",
            ),
            website: plain("hospitalcentraldosul.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Liderança de uma equipe de "),
                  b("12 profissionais de enfermagem"),
                  t(
                    " por plantão em uma unidade de 24 leitos, com distribuição dos pacientes por gravidade e perfil da equipe.",
                  ),
                ),
                li(
                  t(
                    "Coliderança de um pacote de cuidados com cateteres que reduziu em ",
                  ),
                  b("38 %"),
                  t(
                    " as infecções de corrente sanguínea em 12 meses, de 1,6 para 1,0 por 1.000 cateteres-dia.",
                  ),
                ),
                li(
                  t(
                    "Atendimento a chamados de resposta rápida e de parada cardiorrespiratória, com recorde da equipe de ",
                  ),
                  b("94 %"),
                  t(" de retorno da circulação em paradas presenciadas."),
                ),
                li(
                  t("Preceptoria de "),
                  b("9 enfermeiros recém-formados"),
                  t(
                    ", todos aprovados na avaliação de competências de 12 semanas.",
                  ),
                ),
                li(
                  t(
                    "Orientação de familiares para ler monitores e planos de cuidado, com a satisfação das famílias na unidade de 82 para ",
                  ),
                  b("91"),
                  t("."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-pt-experience-2",
          fields: {
            title: plain("Enfermeira assistencial, UTI cirúrgica"),
            company: plain("Hospital Universitário do Sul"),
            location: plain("Porto Alegre, RS"),
            companyContext: plain("Hospital universitário com 520 leitos"),
            website: plain("hospitaluniversitariosul.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("Cuidado de "),
                  b("2 pacientes críticos"),
                  t(
                    " por plantão após cirurgias cardíacas, torácicas e de transplante, com terapia renal contínua e suporte de ECMO.",
                  ),
                ),
                li(
                  t("Atuação na equipe de reforço da pandemia, com até "),
                  b("6 pacientes ventilados em posição prona"),
                  t(" por plantão, junto aos fisioterapeutas respiratórios."),
                ),
                li(
                  t(
                    "Criação de um checklist de dor e sedação que reduziu o tempo médio de ventilação mecânica em ",
                  ),
                  b("1,4 dia"),
                  t("."),
                ),
                li(
                  t(
                    "Registros no prontuário eletrônico com menos de 2 % de erros nas auditorias de 4 trimestres.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-pt-experience-3",
          fields: {
            title: plain("Enfermeira, clínica médico-cirúrgica"),
            company: plain("Hospital Comunitário Zona Norte"),
            location: plain("Porto Alegre, RS"),
            companyContext: plain("Hospital comunitário com 210 leitos"),
            website: plain("hospitalzonanorte.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("Assistência a "),
                  b("5 a 6 pacientes"),
                  t(
                    " em uma unidade de 32 leitos, com medicação no horário acima de 98 %.",
                  ),
                ),
                li(
                  t(
                    "Implantação de rondas de mobilização precoce que reduziram as quedas de pacientes em ",
                  ),
                  b("27 %"),
                  t(" no primeiro ano."),
                ),
                li(
                  t(
                    "Orientação de pacientes e cuidadores sobre o plano de alta, com redução de ",
                  ),
                  b("11 %"),
                  t(" nas reinternações em 30 dias da unidade."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-pt-internship",
      type: "internship",
      title: "Estágios",
      entries: [
        {
          id: "persona-healthcare-pt-internship-1",
          fields: {
            title: plain("Estudante de Enfermagem, prática em UTI cardíaca"),
            company: plain("Hospital Central do Sul"),
            location: plain("Porto Alegre, RS"),
            companyContext: plain("Hospital de trauma de referência"),
            website: plain("hospitalcentraldosul.example.com"),
            startDate: plain("Jan 2017"),
            endDate: plain("May 2017"),
            description: prose(
              ul(
                li(
                  t("Cumprimento de "),
                  b("180 horas supervisionadas"),
                  t(
                    " na UTI cardíaca, no cuidado de pacientes em pós-operatório sob um preceptor.",
                  ),
                ),
                li(
                  t(
                    "Apresentação de um estudo de caso sobre prevenção de delirium, que a unidade incluiu no seu material de integração.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-pt-internship-2",
          fields: {
            title: plain("Estudante de Enfermagem, rodízio no pronto-socorro"),
            company: plain("Hospital Comunitário Zona Norte"),
            location: plain("Porto Alegre, RS"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Sep 2016"),
            endDate: plain("Dec 2016"),
            description: prose(
              ul(
                li(
                  t("Prática de triagem e curativos ao longo de "),
                  b("120 horas supervisionadas"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-pt-organizations",
      type: "organizations",
      title: "Organizações",
      entries: [
        {
          id: "persona-healthcare-pt-organizations-1",
          fields: {
            role: plain("Enfermeira voluntária"),
            organization: plain("Feira de Saúde Comunitária da Restinga"),
            startDate: plain("Apr 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Coordenação gratuita de aferição de pressão arterial e glicemia para cerca de ",
                  ),
                  b("300 moradores"),
                  t(" a cada primavera."),
                ),
                li(
                  t(
                    "Encaminhamento de moradores com valores altos a unidades básicas de saúde do bairro.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-pt-organizations-2",
          fields: {
            role: plain("Instrutora, Dia da Ressuscitação"),
            organization: plain("Conselho Regional de Enfermagem do RS"),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Treinamento de mais de "),
                  b("400 moradores"),
                  t(
                    " em ressuscitação cardiopulmonar apenas com as mãos e no uso de desfibriladores externos automáticos.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-pt-education",
      type: "education",
      title: "Formação",
      entries: [
        {
          id: "persona-healthcare-pt-education-1",
          fields: {
            institution: plain("UFRGS, Escola de Enfermagem"),
            degree: plain("Mestrado Profissional em Enfermagem"),
            location: plain("Porto Alegre, RS"),
            startDate: plain("2021"),
            endDate: plain("2023"),
            details: prose(
              p(
                t(
                  "Curso em meio período, concluído com trabalho em tempo integral. Produto final: um currículo de simulação para novos enfermeiros de UTI, hoje usado por dois hospitais. Veja a ",
                ),
                link(
                  "página do programa",
                  "https://example.com/mestrado-enfermagem",
                ),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-pt-education-2",
          fields: {
            institution: plain("Universidade Federal de Santa Maria"),
            degree: plain("Bacharelado em Enfermagem"),
            location: plain("Santa Maria, RS"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "Conclusão com louvor (média 9,2). Membro do centro acadêmico de Enfermagem e da liga de terapia intensiva.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-pt-certifications",
      type: "certifications",
      title: "Certificações",
      entries: [
        {
          id: "persona-healthcare-pt-certifications-1",
          fields: {
            name: plain("Registro profissional de enfermeira, COREN-RS"),
            issuer: plain("Conselho Regional de Enfermagem do RS"),
            url: plain("coren-rs.example.com/verificar"),
          },
        },
        {
          id: "persona-healthcare-pt-certifications-2",
          fields: {
            name: plain("Especialização em Enfermagem em Terapia Intensiva"),
            issuer: plain("Associação Brasileira de Enfermagem Intensiva"),
            url: plain("enfermagemintensiva.example.com/certificacao"),
          },
        },
        {
          id: "persona-healthcare-pt-certifications-3",
          fields: {
            name: plain("Advanced Cardiovascular Life Support (ACLS)"),
            issuer: plain("American Heart Association"),
            url: plain("heart.example.com/acls"),
          },
        },
        {
          id: "persona-healthcare-pt-certifications-4",
          fields: {
            name: plain("Basic Life Support (BLS)"),
            issuer: plain("American Heart Association"),
            url: plain("heart.example.com/bls"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-pt-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-pt-skills-1",
          fields: {
            name: plain("Ventilação mecânica"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-2",
          fields: {
            name: plain("Monitorização hemodinâmica"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-3",
          fields: {
            name: plain("Infusões de vasoativos e sedação"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-4",
          fields: {
            name: plain("Terapia renal contínua"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-5",
          fields: {
            name: plain("Cuidado de ECMO à beira do leito"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-6",
          fields: {
            name: plain("Resposta rápida e parada cardíaca"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-7",
          fields: {
            name: plain("Prontuário eletrônico hospitalar"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-8",
          fields: {
            name: plain("Orientação de pacientes e familiares"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-9",
          fields: {
            name: plain("Preceptoria e gestão de unidade"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-pt-skills-10",
          fields: {
            name: plain("Pacotes de prevenção de infecção"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-pt-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-pt-languages-1",
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-pt-languages-2",
          fields: { name: plain("Inglês"), level: plain("Professional") },
        },
        {
          id: "persona-healthcare-pt-languages-3",
          fields: {
            name: plain("Libras"),
            level: plain("Basic"),
          },
        },
      ],
    },
  ],
};
