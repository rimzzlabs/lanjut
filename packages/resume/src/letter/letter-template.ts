import type { ResumeLanguage } from "../types";

/** What the text knows. An unknown fact is a placeholder in square brackets. */
export interface TemplateWords {
  role: string;
  company: string;
  /** What draws the person to the job. Only they can say it. */
  reason: string;
  jobTitle: string;
  employer: string;
  /** One result of the person that fits the posting. Only they can say it. */
  result: string;
}

export interface LetterTemplate {
  placeholders: TemplateWords;
  /** The role, the company, and why this job. */
  opening: (words: TemplateWords) => string;
  /** The newest job of the résumé, as one sentence. */
  job: (words: TemplateWords) => string;
  /** In place of the job, for a résumé that has a headline and no job yet. */
  headline: (headline: string) => string;
  /** The result, and how the person starts in a new team. */
  proof: (words: TemplateWords) => string;
  /** The next step, and thanks. */
  close: string;
}

/**
 * The letter that a new cover letter starts with, one per language. It says
 * nothing about the person that they did not write: a fact is a slot, and the
 * other sentences are plans. The page needs it short, 120 to 170 words.
 */
export const LETTER_TEMPLATES: Record<ResumeLanguage, LetterTemplate> = {
  en: {
    placeholders: {
      role: "[role]",
      company: "[Company]",
      reason: "[what interests you about the job]",
      jobTitle: "[job title]",
      employer: "[employer]",
      result: "[a result with a number]",
    },
    opening: ({ role, company, reason }) =>
      `I am applying for the position of ${role} at ${company}. What interests me most about this job is ${reason}. I have read the posting carefully, and the work it describes is the work I want to do next.`,
    job: ({ jobTitle, employer }) =>
      `My most recent position is ${jobTitle} at ${employer}.`,
    headline: (headline) => `My professional background: ${headline}.`,
    proof: ({ result }) =>
      `The result from my work that I value most is ${result}. I mention it because your posting asks for the same kind of work. In a new job, I first learn how the team works and what it needs most. Then I agree on clear goals, share my progress early, and finish what I start.`,
    close:
      "I would be glad to talk with you about the position and about what you expect from the first few months. My contact details are at the top of this letter, and my résumé describes my experience in more detail. Thank you for taking the time to read my application.",
  },
  id: {
    placeholders: {
      role: "[posisi]",
      company: "[Perusahaan]",
      reason: "[hal yang menarik dari pekerjaan ini]",
      jobTitle: "[jabatan]",
      employer: "[tempat bekerja]",
      result: "[hasil kerja dengan angka]",
    },
    opening: ({ role, company, reason }) =>
      `Saya ingin melamar posisi ${role} di ${company}. Yang paling menarik bagi saya dari pekerjaan ini adalah ${reason}. Saya sudah membaca lowongannya dengan saksama, dan pekerjaan yang dijelaskan di sana adalah pekerjaan yang ingin saya lakukan selanjutnya. Saya ingin mengerjakannya bersama tim Bapak/Ibu.`,
    job: ({ jobTitle, employer }) =>
      `Posisi terbaru saya adalah ${jobTitle} di ${employer}.`,
    headline: (headline) => `Latar belakang profesional saya: ${headline}.`,
    proof: ({ result }) =>
      `Hasil kerja yang paling berarti bagi saya adalah ${result}. Saya menyebutkannya karena lowongan ini membutuhkan jenis pekerjaan yang sama. Di tempat kerja baru, saya lebih dulu mempelajari cara kerja tim dan hal yang paling dibutuhkan. Setelah itu, saya menyepakati target yang jelas, melaporkan kemajuan sejak awal, dan menyelesaikan apa yang sudah saya mulai.`,
    close:
      "Saya berharap dapat berbicara dengan Bapak/Ibu tentang posisi ini dan tentang harapan perusahaan untuk beberapa bulan pertama. Kontak saya ada di bagian atas surat ini, dan CV saya menjelaskan pengalaman saya dengan lebih lengkap. Terima kasih atas waktu Bapak/Ibu untuk membaca lamaran saya.",
  },
  fr: {
    placeholders: {
      role: "[intitulé du poste]",
      company: "[Entreprise]",
      reason: "[ce qui vous attire dans ce poste]",
      jobTitle: "[votre fonction]",
      employer: "[employeur]",
      result: "[un résultat chiffré]",
    },
    opening: ({ role, company, reason }) =>
      `Je vous adresse ma candidature au poste de ${role} chez ${company}. Ce qui m’intéresse le plus dans ce travail : ${reason}. J’ai lu votre annonce avec attention, et les missions qu’elle décrit sont celles que je souhaite exercer aujourd’hui. J’aimerais les mener au sein de votre équipe.`,
    job: ({ jobTitle, employer }) =>
      `Mon expérience la plus récente : ${jobTitle} chez ${employer}.`,
    headline: (headline) => `Mon profil professionnel : ${headline}.`,
    proof: ({ result }) =>
      `Le résultat qui compte le plus pour moi est ${result}. Je le cite parce que votre annonce demande le même type de travail. Quand j’arrive dans une équipe, je commence par comprendre son fonctionnement et ses priorités. Ensuite, je fixe avec elle des objectifs clairs, je partage mes avancées assez tôt et je termine ce que j’ai commencé.`,
    close:
      "Un entretien me permettrait de mieux comprendre vos attentes pour les premiers mois et de répondre à vos questions. Mes coordonnées figurent en haut de cette lettre, et mon CV détaille mon parcours. Je vous remercie du temps que vous consacrez à ma candidature.",
  },
  es: {
    placeholders: {
      role: "[puesto]",
      company: "[Empresa]",
      reason: "[lo que te atrae del trabajo]",
      jobTitle: "[tu cargo]",
      employer: "[empleador]",
      result: "[un resultado con una cifra]",
    },
    opening: ({ role, company, reason }) =>
      `Quiero presentar mi candidatura al puesto de ${role} en ${company}. Lo que más me interesa de este trabajo es ${reason}. He leído la oferta con atención, y el trabajo que describe es el que quiero hacer ahora. Me gustaría hacerlo con su equipo.`,
    job: ({ jobTitle, employer }) =>
      `Mi puesto más reciente es ${jobTitle} en ${employer}.`,
    headline: (headline) => `Mi perfil profesional: ${headline}.`,
    proof: ({ result }) =>
      `El resultado de mi trabajo que más valoro es ${result}. Lo menciono porque la oferta pide el mismo tipo de trabajo. Cuando llego a un equipo, primero aprendo cómo funciona y qué necesita con más urgencia. Después acuerdo objetivos claros, comparto mis avances pronto y termino lo que empiezo.`,
    close:
      "Me gustaría hablar con ustedes sobre el puesto y sobre lo que esperan de los primeros meses. Mis datos de contacto están al principio de esta carta, y mi currículum explica mi experiencia con más detalle. Gracias por el tiempo que dedican a leer mi candidatura.",
  },
  de: {
    placeholders: {
      role: "[Stelle]",
      company: "[Unternehmen]",
      reason: "[was dich an der Stelle reizt]",
      jobTitle: "[deine Position]",
      employer: "[Arbeitgeber]",
      result: "[ein Ergebnis mit einer Zahl]",
    },
    // The greeting ends with a comma, so the letter goes on in lower case.
    opening: ({ role, company, reason }) =>
      `ich bewerbe mich bei ${company} als ${role}. Das interessiert mich an dieser Stelle am meisten: ${reason}. Ich habe Ihre Ausschreibung genau gelesen, und die Arbeit, die Sie dort beschreiben, möchte ich als Nächstes machen. Am liebsten mache ich sie in Ihrem Team.`,
    job: ({ jobTitle, employer }) =>
      `Meine jüngste berufliche Station: ${jobTitle} bei ${employer}.`,
    headline: (headline) => `Mein beruflicher Hintergrund: ${headline}.`,
    proof: ({ result }) =>
      `Dieses Ergebnis meiner Arbeit ist mir am wichtigsten: ${result}. Ich nenne es, weil Ihre Ausschreibung die gleiche Art von Arbeit verlangt. In einem neuen Team lerne ich zuerst, wie es arbeitet und was es am dringendsten braucht. Danach vereinbare ich klare Ziele, zeige früh, wie weit ich bin, und bringe zu Ende, was ich angefangen habe.`,
    close:
      "Gern spreche ich mit Ihnen über die Stelle und darüber, was Sie in den ersten Monaten erwarten. Meine Kontaktdaten stehen oben in diesem Brief, und mein Lebenslauf beschreibt meine Erfahrung genauer. Vielen Dank, dass Sie sich Zeit für meine Bewerbung nehmen.",
  },
  pt: {
    placeholders: {
      role: "[cargo]",
      company: "[Empresa]",
      reason: "[o que atrai você na vaga]",
      jobTitle: "[seu cargo]",
      employer: "[empregador]",
      result: "[um resultado com um número]",
    },
    opening: ({ role, company, reason }) =>
      `Quero me candidatar à vaga de ${role} na empresa ${company}. O que mais me interessa neste trabalho é ${reason}. Li a descrição da vaga com atenção, e o trabalho descrito nela é o que quero fazer agora. Gostaria de fazer isso com a equipe de vocês.`,
    job: ({ jobTitle, employer }) =>
      `Meu cargo mais recente é ${jobTitle} na empresa ${employer}.`,
    headline: (headline) => `Meu perfil profissional: ${headline}.`,
    proof: ({ result }) =>
      `O resultado do meu trabalho que mais valorizo é ${result}. Cito esse exemplo porque a vaga pede o mesmo tipo de trabalho. Quando entro em uma equipe, primeiro entendo como ela funciona e do que mais precisa. Depois combino metas claras, mostro meu progresso desde cedo e termino o que começo.`,
    close:
      "Gostaria de conversar com vocês sobre a vaga e sobre o que esperam dos primeiros meses. Meus dados de contato estão no início desta carta, e meu currículo traz mais detalhes da minha experiência. Agradeço o tempo dedicado à leitura da minha candidatura.",
  },
  zh: {
    placeholders: {
      role: "[职位]",
      company: "[公司]",
      reason: "[这份工作吸引你的地方]",
      jobTitle: "[你的职位]",
      employer: "[任职公司]",
      result: "[一项带数字的成果]",
    },
    opening: ({ role, company, reason }) =>
      `我希望应聘${company}的${role}一职。这份工作最吸引我的是${reason}。我仔细阅读了招聘信息，其中描述的工作正是我接下来想做的，也希望能与您的团队一起完成。`,
    job: ({ jobTitle, employer }) => `我最近的职位是${employer}的${jobTitle}。`,
    headline: (headline) => `我的专业背景：${headline}。`,
    proof: ({ result }) =>
      `在过去的工作中，我最看重的一项成果是${result}。之所以提到它，是因为贵公司的招聘信息对这类工作也有要求。加入新团队后，我会先了解团队的工作方式和最迫切的需求，再商定清晰的目标，及早同步进展，并把开始的事情做完。`,
    close:
      "希望有机会与您进一步沟通，了解这个职位以及您对入职后头几个月的期待。我的联系方式在这封信的开头，简历中有更详细的工作经历。感谢您抽出时间阅读我的求职信。",
  },
};
