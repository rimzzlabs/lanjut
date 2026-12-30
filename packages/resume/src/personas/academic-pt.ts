import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemplo acadêmico em português do Brasil: Gustavo Pereira, pesquisador de pós-doutorado em Campinas. */
export const PERSONA_ACADEMIC_PT: Resume = {
  id: "persona-academic-pt",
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
      firstName: plain("Gustavo"),
      lastName: plain("Pereira"),
      jobTitle: plain("Pesquisador de pós-doutorado"),
      email: plain("gustavo.pereira@example.com"),
      phone: plain("+5519912345098"),
      city: plain("Campinas"),
      province: plain("SP"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "persona-academic-pt-link-orcid",
        platform: "orcid",
        url: "orcid.org/0000-0002-4417-0583",
      },
      {
        id: "persona-academic-pt-link-scholar",
        platform: "scholar",
        url: "scholar.google.com/citations?user=gpereira",
      },
      {
        id: "persona-academic-pt-link-website",
        platform: "website",
        url: "gustavopereira.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-academic-pt-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "persona-academic-pt-summary-1",
          fields: {
            body: prose(
              p(
                t("Cientista ambiental com "),
                b("6 anos"),
                t(" de pesquisa sobre o "),
                b("ciclo do nitrogênio em bacias hidrográficas"),
                t(
                  " e os efeitos de queimadas na qualidade da água de córregos. Autor de ",
                ),
                b("11 artigos revisados por pares"),
                t(", com foco em "),
                i("amostragem de campo em larga escala"),
                t(
                  " e em fluxos de dados reprodutíveis em R e Python. Vivência na coordenação de pequenas equipes de campo, na captação de recursos e na orientação de estudantes de pós-graduação.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-pt-experience",
      type: "experience",
      title: "Experiência",
      entries: [
        {
          id: "persona-academic-pt-experience-1",
          fields: {
            title: plain("Pesquisador de pós-doutorado"),
            company: plain("Instituto Paulista de Recursos Hídricos"),
            location: plain("Campinas, SP"),
            companyContext: plain(
              "Instituto independente que estuda as bacias hidrográficas do interior paulista",
            ),
            website: plain("iprh.example.com"),
            startDate: plain("Sep 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Coordenação de um estudo de "),
                  b("3 anos"),
                  t(" sobre a exportação de nitrato após queimadas em "),
                  b("24 microbacias de cabeceira"),
                  t(", com uma equipe de 2 técnicos e 4 estudantes."),
                ),
                li(
                  t("Montagem de uma rede de "),
                  b("60 sensores"),
                  t(
                    " que registra a química da água a cada 15 minutos e reduziu as viagens de coleta manual em ",
                  ),
                  b("45 %"),
                  t("."),
                ),
                li(
                  t("Criação de um "),
                  link(
                    "pacote em R para limpeza de dados de córregos",
                    "https://github.com/gpereira/corregotidy",
                  ),
                  t(", hoje usado por "),
                  b("9 grupos de pesquisa"),
                  t("."),
                ),
                li(
                  t("Captação de "),
                  b("R$ 310.000"),
                  t(
                    " em novos recursos, como pesquisador associado em duas propostas de financiamento.",
                  ),
                ),
                li(
                  t("Orientação de "),
                  b("5 estudantes de pós-graduação"),
                  t(
                    " e oficina anual de métodos de campo para 18 participantes.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-experience-2",
          fields: {
            title: plain("Pesquisador de doutorado"),
            company: plain("Unicamp, Instituto de Geociências"),
            location: plain("Campinas, SP"),
            companyContext: plain(""),
            website: plain("unicamp.example.edu"),
            startDate: plain("Aug 2017"),
            endDate: plain("Aug 2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Estudo da retenção de nitrogênio em áreas úmidas restauradas em ",
                  ),
                  b("12 locais"),
                  t(" ao longo de "),
                  b("4 safras"),
                  t("."),
                ),
                li(
                  t("Análise de mais de "),
                  b("8.000 amostras de água"),
                  t(
                    " por cromatografia iônica, com redução do tempo de processamento de 3 dias para ",
                  ),
                  b("6 horas"),
                  t(" por meio de um fluxo automatizado."),
                ),
                li(
                  t("Apresentação de resultados em "),
                  b("7 congressos nacionais"),
                  t(" e prêmio de melhor apresentação de estudante em 2021."),
                ),
                li(
                  t("Treinamento de "),
                  b("10 estudantes de graduação"),
                  t(
                    " como auxiliares de campo, em coleta e segurança de laboratório.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-experience-3",
          fields: {
            title: plain("Técnico de pesquisa"),
            company: plain("Laboratório de Ecologia do Lago Paranoá"),
            location: plain("Brasília, DF"),
            companyContext: plain(""),
            website: plain("ecolago.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Jul 2017"),
            description: prose(
              ul(
                li(
                  t("Levantamentos mensais de qualidade da água em "),
                  b("15 lagos"),
                  t(" e manutenção de um banco de monitoramento de "),
                  b("10 anos"),
                  t("."),
                ),
                li(
                  t("Redução de "),
                  b("60 %"),
                  t(
                    " nos erros de etiquetagem de amostras, com frascos de código de barras e um registro compartilhado.",
                  ),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-pt-education",
      type: "education",
      title: "Formação",
      entries: [
        {
          id: "persona-academic-pt-education-1",
          fields: {
            institution: plain("Unicamp"),
            degree: plain("Doutorado em Ciências Ambientais"),
            location: plain("Campinas, SP"),
            startDate: plain("2017"),
            endDate: plain("2022"),
            details: prose(
              p(
                t("Tese: "),
                i(
                  "Retenção de nitrogênio em áreas úmidas restauradas sob chuvas variáveis",
                ),
                t(
                  ". Orientador: Prof. Dr. Daniel Moreira. Bolsa de doutorado financiada por agência nacional de fomento.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-education-2",
          fields: {
            institution: plain("Universidade Federal do Paraná"),
            degree: plain("Mestrado em Ecologia"),
            location: plain("Curitiba, PR"),
            startDate: plain("2013"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Dissertação sobre a carga de fósforo em pequenos lagos. Conclusão com distinção.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-education-3",
          fields: {
            institution: plain("Universidade Federal do Paraná"),
            degree: plain("Bacharelado em Biologia Ambiental"),
            location: plain("Curitiba, PR"),
            startDate: plain("2009"),
            endDate: plain("2013"),
            details: prose(
              p(
                t(
                  "Conclusão com honras (média 9,4). Iniciação científica no laboratório de ecologia aquática.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-pt-publications",
      type: "custom",
      title: "Publicações",
      variant: "list",
      entries: [
        {
          id: "persona-academic-pt-publications-1",
          fields: {
            title: plain(
              "Efeitos de queimadas na exportação de nitrato em córregos florestais de cabeceira",
            ),
            subtitle: plain("Revista de Hidrologia e Biogeoquímica"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("Primeiro autor. Citado "), b("38 vezes"), t(".")),
            ),
          },
        },
        {
          id: "persona-academic-pt-publications-2",
          fields: {
            title: plain(
              "Redes de sensores para química contínua da água: lições de três temporadas de campo",
            ),
            subtitle: plain("Monitoramento Ambiental e Métodos"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Escrito com 6 colaboradores. Veja o "),
                link(
                  "conjunto de dados aberto",
                  "https://example.com/data/corregos",
                ),
                t("."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-publications-3",
          fields: {
            title: plain(
              "Retenção de nitrogênio em áreas úmidas restauradas sob chuva variável",
            ),
            subtitle: plain("Cartas de Restauração Ecológica"),
            startDate: plain("2022"),
            endDate: plain("2022"),
            description: prose(
              p(t("Primeiro autor. Baseado na tese de doutorado.")),
            ),
          },
        },
        {
          id: "persona-academic-pt-publications-4",
          fields: {
            title: plain("Carga de fósforo em pequenos lagos glaciais"),
            subtitle: plain("Revista de Ciência de Águas Doces"),
            startDate: plain("2016"),
            endDate: plain("2016"),
            description: prose(
              p(t("Segundo autor, a partir da dissertação de mestrado.")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-pt-grants",
      type: "custom",
      title: "Bolsas e prêmios",
      variant: "list",
      entries: [
        {
          id: "persona-academic-pt-grants-1",
          fields: {
            title: plain("Auxílio para pesquisador em início de carreira"),
            subtitle: plain("Fundação Nacional de Ciências Ambientais"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(
                b("R$ 180.000"),
                t(
                  " em 3 anos para o estudo da qualidade da água após queimadas.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-grants-2",
          fields: {
            title: plain("Melhor apresentação de estudante"),
            subtitle: plain(
              "Encontro Anual da Sociedade de Ciências Aquáticas",
            ),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              p(
                t("Escolhido entre "),
                b("140"),
                t(" apresentações de estudantes."),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-grants-3",
          fields: {
            title: plain("Bolsa de doutorado"),
            subtitle: plain("Conselho Nacional de Ciência"),
            startDate: plain("2018"),
            endDate: plain("2018"),
            description: prose(
              p(
                t(
                  "Três anos de financiamento integral para a pesquisa de doutorado.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-pt-organizations",
      type: "organizations",
      title: "Organizações",
      entries: [
        {
          id: "persona-academic-pt-organizations-1",
          fields: {
            role: plain("Parecerista"),
            organization: plain("Revista de Hidrologia e Biogeoquímica"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Revisão de "),
                  b("14 manuscritos"),
                  t(" sobre química de córregos e modelagem de bacias."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-pt-organizations-2",
          fields: {
            role: plain("Monitor de disciplina"),
            organization: plain(
              "Unicamp, Introdução à Análise de Dados Ambientais",
            ),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("Aulas práticas de R para "),
                  b("60 estudantes"),
                  t(" por ano e reescrita dos exercícios da disciplina."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-pt-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-pt-skills-1",
          fields: { name: plain("R e tidyverse"), level: plain("Expert") },
        },
        {
          id: "persona-academic-pt-skills-2",
          fields: {
            name: plain("Python (pandas, scikit-learn)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-pt-skills-3",
          fields: {
            name: plain("Modelagem estatística"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-pt-skills-4",
          fields: {
            name: plain("Hidroquímica e análise laboratorial"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-pt-skills-5",
          fields: {
            name: plain("SIG (QGIS, ArcGIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-pt-skills-6",
          fields: {
            name: plain("Redes de sensores e instrumentação de campo"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-pt-skills-7",
          fields: {
            name: plain("Redação de propostas de fomento"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-pt-skills-8",
          fields: {
            name: plain("Escrita científica"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-pt-skills-9",
          fields: {
            name: plain("Pesquisa reprodutível (Git, Quarto)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-pt-skills-10",
          fields: {
            name: plain("Orientação de estudantes"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-academic-pt-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-pt-languages-1",
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "persona-academic-pt-languages-2",
          fields: { name: plain("Inglês"), level: plain("Professional") },
        },
        {
          id: "persona-academic-pt-languages-3",
          fields: { name: plain("Espanhol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
