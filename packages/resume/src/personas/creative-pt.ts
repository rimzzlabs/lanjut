import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemplo criativo em português do Brasil: Beatriz Almeida, designer de marca no Rio de Janeiro. */
export const PERSONA_CREATIVE_PT: Resume = {
  id: "persona-creative-pt",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "pt",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Beatriz"),
      lastName: plain("Almeida"),
      jobTitle: plain("Designer de marca sênior"),
      email: plain("beatriz.almeida@example.com"),
      phone: plain("+5521912345678"),
      city: plain("Rio de Janeiro"),
      province: plain("RJ"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "persona-creative-pt-link-behance",
        platform: "behance",
        url: "behance.net/beatrizalmeida",
      },
      {
        id: "persona-creative-pt-link-website",
        platform: "website",
        url: "beatrizalmeida.example.com",
      },
      {
        id: "persona-creative-pt-link-instagram",
        platform: "instagram",
        url: "instagram.com/beatriz.almeida.studio",
      },
    ],
  },
  sections: [
    {
      id: "persona-creative-pt-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "persona-creative-pt-summary-1",
          fields: {
            body: prose(
              p(
                t("Designer de marca com "),
                b("9 anos"),
                t(
                  " de experiência em identidades, sistemas editoriais e campanhas de lançamento para clientes de consumo e cultura. Conhecida por transformar um briefing vago em uma ",
                ),
                i("voz visual clara"),
                t(
                  " que as equipes aplicam sem um designer na sala. Forte em tipografia, direção de arte e estratégia conduzida em workshops.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-pt-experience",
      type: "experience",
      title: "Experiência",
      entries: [
        {
          id: "persona-creative-pt-experience-1",
          fields: {
            title: plain("Designer de marca sênior"),
            company: plain("Estúdio Guanabara"),
            location: plain("Rio de Janeiro, RJ"),
            companyContext: plain(
              "Estúdio independente de branding com 24 designers e estrategistas",
            ),
            website: plain("estudioguanabara.example.com"),
            startDate: plain("Feb 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t(
                    "Condução de projetos de identidade, da pesquisa ao manual de marca, para ",
                  ),
                  b("12 clientes"),
                  t(" por ano, de startups de alimentação a museus regionais."),
                ),
                li(
                  t(
                    "Reformulação do modelo de manual de marca do estúdio, com redução de ",
                  ),
                  b("35 %"),
                  t(
                    " no tempo de entrega e de quatro para duas rodadas de revisão com o cliente.",
                  ),
                ),
                li(
                  t(
                    "Direção de arte de uma campanha sazonal para uma marca de bebidas, que alcançou ",
                  ),
                  b("2,4 milhões"),
                  t(" de pessoas e elevou as vendas no ponto de venda em "),
                  b("18 %"),
                  t("."),
                ),
                li(
                  t(
                    "Condução de workshops de dois dias sobre naming e posicionamento com fundadores e redação da apresentação de estratégia que os segue.",
                  ),
                ),
                li(
                  t(
                    "Mentoria de três designers juniores e revisão de todas as decisões de tipografia e cor antes das apresentações aos clientes.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-pt-experience-2",
          fields: {
            title: plain("Designer de marca"),
            company: plain("Agência Tijuca"),
            location: plain("Niterói, RJ"),
            companyContext: plain(""),
            website: plain("agenciatijuca.example.com"),
            startDate: plain("Jun 2018"),
            endDate: plain("Jan 2021"),
            description: prose(
              ul(
                li(
                  t("Criação de sistemas visuais para mais de "),
                  b("20"),
                  t(
                    " marcas do varejo e da hotelaria, com logotipos, embalagens e sinalização.",
                  ),
                ),
                li(
                  t(
                    "Desenvolvimento de um sistema modular de embalagens para uma marca de chá, que reduziu os custos de impressão em ",
                  ),
                  b("22 %"),
                  t(" em "),
                  b("14 itens"),
                  t("."),
                ),
                li(
                  t(
                    "Trabalho conjunto com redatores nos guias de tom de voz usados por vendas e atendimento ao cliente.",
                  ),
                ),
                li(
                  t("Apresentação semanal de conceitos aos clientes, com "),
                  b("7 de 9"),
                  t(" pitches vencidos no meu último ano."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-pt-experience-3",
          fields: {
            title: plain("Designer gráfica júnior"),
            company: plain("Editora Serra Azul"),
            location: plain("Petrópolis, RJ"),
            companyContext: plain(""),
            website: plain("editoraserraazul.example.com"),
            startDate: plain("Aug 2016"),
            endDate: plain("May 2018"),
            description: prose(
              ul(
                li(
                  t(
                    "Diagramação de livros, cartazes e uma revista trimestral no InDesign para uma editora independente.",
                  ),
                ),
                li(
                  t(
                    "Preparo de arquivos prontos para impressão e revisão de mais de ",
                  ),
                  b("60"),
                  t(" títulos sem erros na reimpressão."),
                ),
                li(
                  t(
                    "Redesenho do grid da revista, que aumentou as assinaturas em ",
                  ),
                  b("12 %"),
                  t(" no primeiro ano."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-pt-education",
      type: "education",
      title: "Formação",
      entries: [
        {
          id: "persona-creative-pt-education-1",
          fields: {
            institution: plain("PUC-Rio"),
            degree: plain("Bacharelado em Design Gráfico"),
            location: plain("Rio de Janeiro, RJ"),
            startDate: plain("2012"),
            endDate: plain("2016"),
            details: prose(
              p(
                t("Graduação com honras. Trabalho de conclusão sobre "),
                i("sinalização para museus pequenos"),
                t(". Monitora do ateliê de tipografia."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-pt-education-2",
          fields: {
            institution: plain("Oficina de Tipografia Carioca"),
            degree: plain("Certificado em Tipografia Avançada"),
            location: plain("Rio de Janeiro, RJ"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            details: prose(
              p(
                t(
                  "Curso noturno sobre desenho de tipos, lettering e fontes variáveis.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-pt-projects",
      type: "projects",
      title: "Projetos",
      entries: [
        {
          id: "persona-creative-pt-projects-1",
          fields: {
            title: plain("Rebranding da Cafeteria do Porto"),
            company: plain("Designer responsável"),
            website: plain("beatrizalmeida.example.com/cafeteria-do-porto"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              ul(
                li(
                  t("Nova identidade, embalagens e "),
                  b("6"),
                  t(" lojas de uma torrefação regional."),
                ),
                li(
                  t("Aumento de "),
                  b("27 %"),
                  t(" no fluxo de clientes no trimestre após o lançamento."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-creative-pt-projects-2",
          fields: {
            title: plain("Série de Cartazes Ateliês Abertos"),
            company: plain("Diretora de arte"),
            website: plain("beatrizalmeida.example.com/atelies-abertos"),
            startDate: plain("2020"),
            endDate: plain("2022"),
            description: prose(
              ul(
                li(
                  t(
                    "Direção de uma série anual de cartazes para um coletivo de ",
                  ),
                  b("40 ateliês"),
                  t(", impressa em duas cores."),
                ),
                li(
                  t("Série completa em "),
                  link(
                    "beatrizalmeida.example.com",
                    "https://beatrizalmeida.example.com/ateliers-abertos",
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
      id: "persona-creative-pt-awards",
      type: "custom",
      variant: "list",
      title: "Prêmios",
      entries: [
        {
          id: "persona-creative-pt-awards-1",
          fields: {
            title: plain("Ouro em Design de Embalagem"),
            subtitle: plain("Prêmio Design Sudeste"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("Pelo sistema da Cafeteria do Porto, escolhido entre "),
                b("310"),
                t(" inscrições."),
              ),
            ),
          },
        },
        {
          id: "persona-creative-pt-awards-2",
          fields: {
            title: plain("Designer revelação do ano"),
            subtitle: plain("Associação Criativa do Rio"),
            startDate: plain("2019"),
            endDate: plain("2019"),
            description: prose(
              p(
                t(
                  "Premiada pela linha de embalagens de chá da Agência Tijuca.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-creative-pt-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-pt-skills-1",
          fields: {
            name: plain("Identidade de marca"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-creative-pt-skills-2",
          fields: { name: plain("Tipografia"), level: plain("Expert") },
        },
        {
          id: "persona-creative-pt-skills-3",
          fields: {
            name: plain("Direção de arte"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-pt-skills-4",
          fields: {
            name: plain("Design de embalagens"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-pt-skills-5",
          fields: { name: plain("Adobe Illustrator"), level: plain("Expert") },
        },
        {
          id: "persona-creative-pt-skills-6",
          fields: { name: plain("Adobe InDesign"), level: plain("Expert") },
        },
        {
          id: "persona-creative-pt-skills-7",
          fields: { name: plain("Figma"), level: plain("Advanced") },
        },
        {
          id: "persona-creative-pt-skills-8",
          fields: {
            name: plain("Noções de motion (After Effects)"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-creative-pt-skills-9",
          fields: {
            name: plain("Facilitação de workshops"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-creative-pt-skills-10",
          fields: {
            name: plain("Trabalho com redatores"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-creative-pt-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-creative-pt-languages-1",
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "persona-creative-pt-languages-2",
          fields: { name: plain("Inglês"), level: plain("Professional") },
        },
        {
          id: "persona-creative-pt-languages-3",
          fields: { name: plain("Espanhol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
