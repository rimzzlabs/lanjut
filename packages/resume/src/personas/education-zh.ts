import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** 简体中文教育类示例：孙宇，高中数学教师（武汉）。 */
export const PERSONA_EDUCATION_ZH: Resume = {
  id: "persona-education-zh",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "zh",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("宇"),
      lastName: plain("孙"),
      jobTitle: plain("数学教师"),
      email: plain("sunyu@example.com"),
      phone: plain("+8613907112233"),
      city: plain("武汉"),
      province: plain("湖北"),
      country: plain("中国"),
    },
    links: [
      {
        id: "persona-education-zh-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/sunyu-math",
      },
      {
        id: "persona-education-zh-link-youtube",
        platform: "youtube",
        url: "youtube.com/@sunyumath",
      },
    ],
  },
  sections: [
    {
      id: "persona-education-zh-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "persona-education-zh-summary-1",
          fields: {
            body: prose(
              p(
                t("拥有 "),
                b("9 年"),
                t("初高中课堂教学经验的数学教师，熟悉高考数学备考。以"),
                i("讲解清晰"),
                t(
                  "和用数据指导教学见长，所带班级连续六年超额完成教学目标。能够牵头教研组、带教新教师，并编写学生真正会用的复习资料。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-zh-experience",
      type: "experience",
      title: "工作经历",
      entries: [
        {
          id: "persona-education-zh-experience-1",
          fields: {
            title: plain("数学教研组长"),
            company: plain("武汉江城中学"),
            location: plain("武汉，中国"),
            companyContext: plain("拥有 1150 名学生的完全中学"),
            website: plain("jiangcheng.example.com"),
            startDate: plain("Sep 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("带领 "),
                  b("9 名教师"),
                  t("的教研组，制定初一至高三 "),
                  b("1150 名学生"),
                  t("的数学课程计划。"),
                ),
                li(
                  t("将初三学生中考数学达到 B 等及以上的比例由 "),
                  b("61%"),
                  t(" 提升到 "),
                  b("78%"),
                  t("，用时三年。"),
                ),
                li(
                  t(
                    "引入每学期的低压力小测和学情分析，将受助学生的成绩差距缩小了 ",
                  ),
                  b("11 分"),
                  t("。"),
                ),
                li(
                  t("开设高中数学拓展选修课，前两年共 "),
                  b("24 名学生"),
                  t("选修，全部通过结业考核。"),
                ),
                li(
                  t("带教新教师并组织每周集体备课，两年内教研组教师留任率达 "),
                  b("100%"),
                  t("。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-zh-experience-2",
          fields: {
            title: plain("高中数学教师"),
            company: plain("武汉光谷实验中学"),
            location: plain("武汉，中国"),
            companyContext: plain(""),
            website: plain("guanggu.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Aug 2021"),
            description: prose(
              ul(
                li(
                  t("承担五个班的高中数学教学，每班最多 "),
                  b("30 名学生"),
                  t("，历年成绩均高于全市平均水平。"),
                ),
                li(
                  t("整理 "),
                  b("400 多份"),
                  t("练习题和详解，目前已在三所合作小学使用。"),
                ),
                li(
                  t("开设每周课后答疑，使 "),
                  b("85%"),
                  t(" 的参加者成绩至少提高一个等级。"),
                ),
                li(
                  t("为学校频道录制讲题短视频，频道为"),
                  link("孙宇数学课", "https://youtube.com/@sunyumath"),
                  t("，累计播放超过 40000 次。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-zh-experience-3",
          fields: {
            title: plain("新入职数学教师"),
            company: plain("武汉北岭中学"),
            location: plain("武汉，中国"),
            companyContext: plain(""),
            website: plain("beiling.example.com"),
            startDate: plain("Sep 2015"),
            endDate: plain("Aug 2017"),
            description: prose(
              ul(
                li(t("完成新教师培养期，全部听课评价均为良好或优秀。")),
                li(
                  t("承担初一至高一教学，所带初二班级期末平均分提高 "),
                  b("9%"),
                  t("。"),
                ),
                li(
                  t("负责组织全国中学生数学竞赛报名，参赛人数翻倍，达到 "),
                  b("140 名"),
                  t("学生。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-zh-education",
      type: "education",
      title: "教育背景",
      entries: [
        {
          id: "persona-education-zh-education-1",
          fields: {
            institution: plain("华中师范大学"),
            degree: plain("教育硕士"),
            location: plain("武汉，中国"),
            startDate: plain("2014"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "以优异成绩毕业。在两所公立中学完成教学实践，并研究高一数学的知识巩固方法。",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-zh-education-2",
          fields: {
            institution: plain("华中师范大学"),
            degree: plain("数学与应用数学学士"),
            location: plain("武汉，中国"),
            startDate: plain("2011"),
            endDate: plain("2014"),
            details: prose(
              p(t("以优异成绩毕业。毕业论文研究图论及其在学校排课中的应用。")),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-zh-certifications",
      type: "certifications",
      title: "证书",
      entries: [
        {
          id: "persona-education-zh-certifications-1",
          fields: {
            name: plain("高级中学数学教师资格证"),
            issuer: plain("湖北省教育厅"),
            url: plain("jiaoyu.example.com/zige"),
          },
        },
        {
          id: "persona-education-zh-certifications-2",
          fields: {
            name: plain("学生保护与安全培训结业"),
            issuer: plain("武汉市教育局"),
            url: plain("whjyj.example.com/anquan"),
          },
        },
        {
          id: "persona-education-zh-certifications-3",
          fields: {
            name: plain("中层干部管理研修结业"),
            issuer: plain("湖北省教师发展中心"),
            url: plain("hbjsfz.example.com/guanli"),
          },
        },
      ],
    },
    {
      id: "persona-education-zh-organizations",
      type: "organizations",
      title: "社团经历",
      entries: [
        {
          id: "persona-education-zh-organizations-1",
          fields: {
            role: plain("教练"),
            organization: plain("武汉市中学生数学奥赛队"),
            startDate: plain("Jan 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("指导 "),
                  b("16 名学生"),
                  t("的队伍，连续四年进入全省前三名。"),
                ),
                li(t("编写每周习题，并组织每月一次的模拟赛。")),
              ),
            ),
          },
        },
        {
          id: "persona-education-zh-organizations-2",
          fields: {
            role: plain("志愿辅导老师"),
            organization: plain("汉江课后辅导社"),
            startDate: plain("2015"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("每学期辅导 "),
                  b("12 名学生"),
                  t("，内容包括数学和学习方法。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-zh-training",
      type: "custom",
      title: "培训与讲座",
      variant: "list",
      entries: [
        {
          id: "persona-education-zh-training-1",
          fields: {
            title: plain("数学课堂的检索练习"),
            subtitle: plain("武汉市教师研修中心"),
            startDate: plain("Mar 2024"),
            endDate: plain("Mar 2024"),
            description: prose(
              ul(
                li(
                  t("为 "),
                  b("60 名教师"),
                  t("主讲半天工作坊，学员评分 4.8 分（满分 5 分）。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-zh-training-2",
          fields: {
            title: plain("新教师带教计划"),
            subtitle: plain("武汉江城中学"),
            startDate: plain("Sep 2022"),
            endDate: plain("Jul 2024"),
            description: prose(
              ul(
                li(
                  t("组织 "),
                  b("12 次"),
                  t("活动，帮助 7 名新教师和实习教师成长。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-zh-skills",
      type: "skills",
      title: "技能",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-zh-skills-1",
          fields: { name: plain("课程设计"), level: plain("Expert") },
        },
        {
          id: "persona-education-zh-skills-2",
          fields: { name: plain("高考数学备考"), level: plain("Expert") },
        },
        {
          id: "persona-education-zh-skills-3",
          fields: {
            name: plain("学情评估与数据分析"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-zh-skills-4",
          fields: { name: plain("课堂管理"), level: plain("Advanced") },
        },
        {
          id: "persona-education-zh-skills-5",
          fields: {
            name: plain("分层教学与特殊需求支持"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-zh-skills-6",
          fields: { name: plain("新教师带教"), level: plain("Advanced") },
        },
        {
          id: "persona-education-zh-skills-7",
          fields: {
            name: plain("GeoGebra 与 Desmos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-zh-skills-8",
          fields: {
            name: plain("Microsoft Excel"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-zh-skills-9",
          fields: { name: plain("教学视频制作"), level: plain("Intermediate") },
        },
        {
          id: "persona-education-zh-skills-10",
          fields: { name: plain("家校沟通"), level: plain("Advanced") },
        },
      ],
    },
    {
      id: "persona-education-zh-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-zh-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "persona-education-zh-languages-2",
          fields: { name: plain("英语"), level: plain("Intermediate") },
        },
        {
          id: "persona-education-zh-languages-3",
          fields: { name: plain("日语"), level: plain("Basic") },
        },
      ],
    },
  ],
};
