import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** Exemplo de educação em português do Brasil: Thiago Ribeiro, professor de matemática no ensino médio em Recife. */
export const PERSONA_EDUCATION_PT: Resume = {
  id: "persona-education-pt",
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
      firstName: plain("Thiago"),
      lastName: plain("Ribeiro"),
      jobTitle: plain("Professor de matemática"),
      email: plain("thiago.ribeiro@example.com"),
      phone: plain("+5581912345678"),
      city: plain("Recife"),
      province: plain("PE"),
      country: plain("Brasil"),
    },
    links: [
      {
        id: "persona-education-pt-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/thiagoribeiro",
      },
      {
        id: "persona-education-pt-link-youtube",
        platform: "youtube",
        url: "youtube.com/@matematicacomthiago",
      },
    ],
  },
  sections: [
    {
      id: "persona-education-pt-summary",
      type: "summary",
      title: "Resumo",
      entries: [
        {
          id: "persona-education-pt-summary-1",
          fields: {
            body: prose(
              p(
                t("Professor de matemática com "),
                b("9 anos"),
                t(
                  " de sala de aula no ensino fundamental e médio, incluindo preparação para o ENEM e para o vestibular. Conhecido pelas ",
                ),
                i("explicações claras"),
                t(
                  " e por um planejamento baseado em dados que melhora os resultados: minhas turmas superaram as metas de aprendizagem seis anos seguidos. Tenho segurança para coordenar uma área, orientar professores iniciantes e criar materiais de revisão que os alunos realmente usam.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-pt-experience",
      type: "experience",
      title: "Experiência",
      entries: [
        {
          id: "persona-education-pt-experience-1",
          fields: {
            title: plain("Coordenador da área de Matemática"),
            company: plain("Colégio Aurora"),
            location: plain("Recife, Brasil"),
            companyContext: plain("Escola mista com 1.150 alunos"),
            website: plain("colegioaurora.example.com"),
            startDate: plain("Sep 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Coordenação de uma equipe de "),
                  b("9 professores"),
                  t(" e definição do currículo de matemática para "),
                  b("1.150 alunos"),
                  t(" do 6º ano do fundamental à 3ª série do médio."),
                ),
                li(
                  t(
                    "Aumento da parcela de alunos do 9º ano com desempenho adequado na avaliação de matemática, de ",
                  ),
                  b("61 %"),
                  t(" para "),
                  b("78 %"),
                  t(" em três anos."),
                ),
                li(
                  t(
                    "Implantação de testes curtos a cada bimestre e análise de lacunas, que reduziram em ",
                  ),
                  b("11 pontos"),
                  t(" a diferença de desempenho dos alunos bolsistas."),
                ),
                li(
                  t("Criação de um curso eletivo de matemática avançada, com "),
                  b("24 alunos"),
                  t(" nos dois primeiros anos e aprovação de todos."),
                ),
                li(
                  t(
                    "Orientação de professores iniciantes e planejamento semanal da equipe, com retenção de ",
                  ),
                  b("100 %"),
                  t(" do grupo em dois anos."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-pt-experience-2",
          fields: {
            title: plain("Professor de matemática"),
            company: plain("Colégio Santa Clara"),
            location: plain("Jaboatão dos Guararapes, Brasil"),
            companyContext: plain(""),
            website: plain("santaclara.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Aug 2021"),
            description: prose(
              ul(
                li(
                  t(
                    "Aulas de matemática para o ensino médio em cinco turmas de até ",
                  ),
                  b("30 alunos"),
                  t(
                    ", com resultados acima da média estadual em todos os anos.",
                  ),
                ),
                li(
                  t("Criação de um banco com mais de "),
                  b("400"),
                  t(
                    " listas de exercícios e resoluções comentadas, hoje usado nas três escolas parceiras.",
                  ),
                ),
                li(
                  t("Plantão de dúvidas semanal no contraturno, que levou "),
                  b("85 %"),
                  t(" dos participantes a subir pelo menos uma nota."),
                ),
                li(
                  t("Gravação de videoaulas curtas para o canal "),
                  link(
                    "Matemática com Thiago",
                    "https://youtube.com/@matematicacomthiago",
                  ),
                  t(", com mais de 40.000 visualizações."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-pt-experience-3",
          fields: {
            title: plain("Professor de matemática em início de carreira"),
            company: plain("Colégio Estadual Boa Vista"),
            location: plain("Olinda, Brasil"),
            companyContext: plain(""),
            website: plain("boavista.example.com"),
            startDate: plain("Sep 2015"),
            endDate: plain("Aug 2017"),
            description: prose(
              ul(
                li(
                  t(
                    "Conclusão do período de acompanhamento inicial, com todas as observações de aula avaliadas como ótimas ou boas.",
                  ),
                ),
                li(
                  t(
                    "Aulas do 6º ano do fundamental à 1ª série do médio e aumento de ",
                  ),
                  b("9 %"),
                  t(
                    " na nota média das provas finais das minhas turmas de 9º ano.",
                  ),
                ),
                li(
                  t("Coordenação da participação na OBMEP, que dobrou para "),
                  b("140 alunos"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-pt-education",
      type: "education",
      title: "Formação",
      entries: [
        {
          id: "persona-education-pt-education-1",
          fields: {
            institution: plain("Universidade Federal de Pernambuco"),
            degree: plain("Especialização em Ensino de Matemática"),
            location: plain("Recife, Brasil"),
            startDate: plain("2014"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Conclusão com louvor. Estágios em duas escolas públicas e pesquisa sobre prática de recuperação de conteúdo no 1º ano do médio.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-pt-education-2",
          fields: {
            institution: plain("Universidade Federal de Pernambuco"),
            degree: plain("Licenciatura em Matemática"),
            location: plain("Recife, Brasil"),
            startDate: plain("2011"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "Conclusão com louvor. Trabalho final sobre teoria dos grafos e seu uso na montagem de horários escolares.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-pt-certifications",
      type: "certifications",
      title: "Certificações",
      entries: [
        {
          id: "persona-education-pt-certifications-1",
          fields: {
            name: plain("Habilitação docente em Matemática"),
            issuer: plain("Secretaria de Ensino de Pernambuco"),
            url: plain("ensino.example.com/habilitacao"),
          },
        },
        {
          id: "persona-education-pt-certifications-2",
          fields: {
            name: plain("Curso de proteção à infância"),
            issuer: plain("Rede Pernambucana de Ensino"),
            url: plain("rpe.example.com/protecao"),
          },
        },
        {
          id: "persona-education-pt-certifications-3",
          fields: {
            name: plain("Curso de gestão pedagógica"),
            issuer: plain("Instituto Federal de Pernambuco"),
            url: plain("ifpe.example.com/gestao"),
          },
        },
      ],
    },
    {
      id: "persona-education-pt-organizations",
      type: "organizations",
      title: "Organizações",
      entries: [
        {
          id: "persona-education-pt-organizations-1",
          fields: {
            role: plain("Treinador"),
            organization: plain("Equipe de Olimpíada de Matemática do Recife"),
            startDate: plain("Jan 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Treinamento de um grupo de "),
                  b("16 alunos"),
                  t(
                    ", que ficou entre os três primeiros da região quatro anos seguidos.",
                  ),
                ),
                li(
                  t(
                    "Elaboração das listas semanais de problemas e organização de simulados mensais.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-pt-organizations-2",
          fields: {
            role: plain("Professor voluntário"),
            organization: plain("Reforço Capibaribe"),
            startDate: plain("2015"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("Acompanhamento de "),
                  b("12 alunos"),
                  t(" por semestre em matemática e técnicas de estudo."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-pt-training",
      type: "custom",
      title: "Treinamentos ministrados",
      variant: "list",
      entries: [
        {
          id: "persona-education-pt-training-1",
          fields: {
            title: plain("Prática de recuperação na aula de matemática"),
            subtitle: plain("Núcleo de Ensino do Recife"),
            startDate: plain("Mar 2024"),
            endDate: plain("Mar 2024"),
            description: prose(
              ul(
                li(
                  t("Oficina de meio período para "),
                  b("60 professores"),
                  t(", avaliada pelos participantes com nota 4,8 de 5."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-pt-training-2",
          fields: {
            title: plain("Mentoria de professores iniciantes"),
            subtitle: plain("Colégio Aurora"),
            startDate: plain("Sep 2022"),
            endDate: plain("Jul 2024"),
            description: prose(
              ul(
                li(
                  t("Programa de "),
                  b("12 encontros"),
                  t(" para 7 professores iniciantes e estagiários."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-pt-skills",
      type: "skills",
      title: "Habilidades",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-pt-skills-1",
          fields: {
            name: plain("Elaboração de currículo"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-pt-skills-2",
          fields: {
            name: plain("Matemática para ENEM e vestibular"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-pt-skills-3",
          fields: {
            name: plain("Avaliação e análise de dados"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-pt-skills-4",
          fields: {
            name: plain("Gestão de sala de aula"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-pt-skills-5",
          fields: {
            name: plain("Diferenciação e inclusão"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-pt-skills-6",
          fields: {
            name: plain("Mentoria de professores"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-pt-skills-7",
          fields: {
            name: plain("GeoGebra e Desmos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-pt-skills-8",
          fields: {
            name: plain("Microsoft Excel"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-pt-skills-9",
          fields: {
            name: plain("Produção de videoaulas"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-pt-skills-10",
          fields: {
            name: plain("Comunicação com as famílias"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-education-pt-languages",
      type: "languages",
      title: "Idiomas",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-pt-languages-1",
          fields: { name: plain("Português"), level: plain("Native") },
        },
        {
          id: "persona-education-pt-languages-2",
          fields: { name: plain("Inglês"), level: plain("Intermediate") },
        },
        {
          id: "persona-education-pt-languages-3",
          fields: { name: plain("Espanhol"), level: plain("Basic") },
        },
      ],
    },
  ],
};
