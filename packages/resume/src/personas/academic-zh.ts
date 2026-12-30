import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** 简体中文学术类示例：王磊，博士后研究员（南京）。 */
export const PERSONA_ACADEMIC_ZH: Resume = {
  id: "persona-academic-zh",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled résumé",
  templateId: "awal",
  language: "zh",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("磊"),
      lastName: plain("王"),
      jobTitle: plain("博士后研究员"),
      email: plain("wanglei@example.com"),
      phone: plain("+8613851234098"),
      city: plain("南京"),
      province: plain("江苏"),
      country: plain("中国"),
    },
    links: [
      {
        id: "persona-academic-zh-link-orcid",
        platform: "orcid",
        url: "orcid.org/0000-0002-4417-0583",
      },
      {
        id: "persona-academic-zh-link-scholar",
        platform: "scholar",
        url: "scholar.google.com/citations?user=wanglei",
      },
      {
        id: "persona-academic-zh-link-website",
        platform: "website",
        url: "wanglei.example.com",
      },
    ],
  },
  sections: [
    {
      id: "persona-academic-zh-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "persona-academic-zh-summary-1",
          fields: {
            body: prose(
              p(
                t("环境科学研究者，拥有 "),
                b("6 年"),
                t("流域"),
                b("氮循环"),
                t("与山火对溪流水质影响的研究经验。已发表 "),
                b("11 篇同行评议论文"),
                t("，专注于"),
                i("大尺度野外采样"),
                t(
                  "，以及基于 R 和 Python 的可复现数据流程。曾带领小型野外团队，参与基金申请，并指导研究生。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-zh-experience",
      type: "experience",
      title: "工作经历",
      entries: [
        {
          id: "persona-academic-zh-experience-1",
          fields: {
            title: plain("博士后研究员"),
            company: plain("江苏省水资源研究院"),
            location: plain("南京"),
            companyContext: plain("研究江淮流域水环境的独立科研机构"),
            website: plain("jswri.example.com"),
            startDate: plain("Sep 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("主导为期 "),
                  b("3 年"),
                  t("的研究，监测 "),
                  b("24 个源头小流域"),
                  t("山火后的硝酸盐输出，团队包括 2 名技术员和 4 名学生。"),
                ),
                li(
                  t("搭建由 "),
                  b("60 台"),
                  t(
                    "记录仪组成的传感器网络，每 15 分钟记录一次溪流水化学数据，使人工采样出差减少 ",
                  ),
                  b("45%"),
                  t("。"),
                ),
                li(
                  t("开发开源的"),
                  link(
                    "溪流数据清洗 R 包",
                    "https://github.com/wanglei/streamtidy",
                  ),
                  t("，目前已有 "),
                  b("9 个课题组"),
                  t("使用。"),
                ),
                li(
                  t("作为两项基金申请的共同负责人，争取到 "),
                  b("200 万元"),
                  t("后续经费。"),
                ),
                li(
                  t("指导 "),
                  b("5 名研究生"),
                  t("，并每年为 18 名学员讲授野外方法培训课。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-zh-experience-2",
          fields: {
            title: plain("博士研究生"),
            company: plain("南京大学地理与海洋科学学院"),
            location: plain("南京"),
            companyContext: plain(""),
            website: plain("nju.example.edu"),
            startDate: plain("Aug 2017"),
            endDate: plain("Aug 2022"),
            description: prose(
              ul(
                li(
                  t("在 "),
                  b("12 个站点"),
                  t("连续 "),
                  b("4 个生长季"),
                  t("研究修复湿地的氮滞留。"),
                ),
                li(
                  t("通过离子色谱分析 "),
                  b("8000 多份"),
                  t("水样，并用脚本化流程把处理时间从 3 天缩短到 "),
                  b("6 小时"),
                  t("。"),
                ),
                li(
                  t("在 "),
                  b("7 场全国性学术会议"),
                  t("上汇报成果，2021 年获研究生最佳报告奖。"),
                ),
                li(
                  t("培训 "),
                  b("10 名本科生"),
                  t("担任野外助理，涵盖采样与实验室安全。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-academic-zh-experience-3",
          fields: {
            title: plain("科研技术员"),
            company: plain("太湖湖泊生态实验室"),
            location: plain("无锡"),
            companyContext: plain(""),
            website: plain("taihu-lab.example.com"),
            startDate: plain("Jun 2015"),
            endDate: plain("Jul 2017"),
            description: prose(
              ul(
                li(
                  t("每月对 "),
                  b("15 个湖泊"),
                  t("开展水质调查，并持续维护一个 "),
                  b("10 年"),
                  t("的监测数据库。"),
                ),
                li(
                  t("引入条码样品瓶和共享登记表，使样品标签错误减少 "),
                  b("60%"),
                  t("。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-zh-education",
      type: "education",
      title: "教育背景",
      entries: [
        {
          id: "persona-academic-zh-education-1",
          fields: {
            institution: plain("南京大学"),
            degree: plain("博士，环境科学"),
            location: plain("南京"),
            startDate: plain("2017"),
            endDate: plain("2022"),
            details: prose(
              p(
                t("博士论文："),
                i("降雨变化下修复湿地的氮滞留研究"),
                t("。导师：陈明远教授。获国家研究生奖学金资助。"),
              ),
            ),
          },
        },
        {
          id: "persona-academic-zh-education-2",
          fields: {
            institution: plain("河海大学"),
            degree: plain("硕士，生态学"),
            location: plain("南京"),
            startDate: plain("2013"),
            endDate: plain("2015"),
            details: prose(
              p(t("硕士论文研究小型湖泊的磷负荷。以优异成绩毕业。")),
            ),
          },
        },
        {
          id: "persona-academic-zh-education-3",
          fields: {
            institution: plain("河海大学"),
            degree: plain("学士，环境生物学"),
            location: plain("南京"),
            startDate: plain("2009"),
            endDate: plain("2013"),
            details: prose(
              p(
                t(
                  "以优异成绩毕业（绩点 3.8/4.0）。大三起在水生生态实验室参与科研训练。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-zh-publications",
      type: "custom",
      title: "发表论文",
      variant: "list",
      entries: [
        {
          id: "persona-academic-zh-publications-1",
          fields: {
            title: plain("山火对溪流硝酸盐的影响"),
            subtitle: plain("水文与生物地球化学学报"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("第一作者。已被引用 "), b("38 次"), t("。")),
            ),
          },
        },
        {
          id: "persona-academic-zh-publications-2",
          fields: {
            title: plain("连续水化学传感器网络"),
            subtitle: plain("环境监测与方法"),
            startDate: plain("2023"),
            endDate: plain("2023"),
            description: prose(
              p(
                t("与 6 位合作者共同撰写。参见"),
                link("开放数据集", "https://example.com/data/streams"),
                t("。"),
              ),
            ),
          },
        },
        {
          id: "persona-academic-zh-publications-3",
          fields: {
            title: plain("修复湿地的氮滞留"),
            subtitle: plain("生态修复快报"),
            startDate: plain("2022"),
            endDate: plain("2022"),
            description: prose(p(t("第一作者。基于博士论文。"))),
          },
        },
        {
          id: "persona-academic-zh-publications-4",
          fields: {
            title: plain("小型湖泊的磷负荷"),
            subtitle: plain("淡水科学评论"),
            startDate: plain("2016"),
            endDate: plain("2016"),
            description: prose(p(t("第二作者，基于硕士论文。"))),
          },
        },
      ],
    },
    {
      id: "persona-academic-zh-grants",
      type: "custom",
      title: "基金与奖项",
      variant: "list",
      entries: [
        {
          id: "persona-academic-zh-grants-1",
          fields: {
            title: plain("青年科学基金"),
            subtitle: plain("国家环境科学基金会"),
            startDate: plain("2024"),
            endDate: plain("2024"),
            description: prose(
              p(t("3 年共 "), b("120 万元"), t("，用于山火后水质研究。")),
            ),
          },
        },
        {
          id: "persona-academic-zh-grants-2",
          fields: {
            title: plain("最佳研究生报告"),
            subtitle: plain("水生科学学会年会"),
            startDate: plain("2021"),
            endDate: plain("2021"),
            description: prose(
              p(t("在 "), b("140"), t(" 场研究生报告中评选产生。")),
            ),
          },
        },
        {
          id: "persona-academic-zh-grants-3",
          fields: {
            title: plain("国家奖学金"),
            subtitle: plain("国家科学委员会"),
            startDate: plain("2018"),
            endDate: plain("2018"),
            description: prose(p(t("为博士研究提供 3 年全额资助。"))),
          },
        },
      ],
    },
    {
      id: "persona-academic-zh-organizations",
      type: "organizations",
      title: "社团经历",
      entries: [
        {
          id: "persona-academic-zh-organizations-1",
          fields: {
            role: plain("审稿人"),
            organization: plain("水文与生物地球化学学报"),
            startDate: plain("2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(t("审阅 "), b("14 篇"), t("关于溪流化学和流域模型的稿件。")),
              ),
            ),
          },
        },
        {
          id: "persona-academic-zh-organizations-2",
          fields: {
            role: plain("助教"),
            organization: plain("南京大学环境数据分析课程"),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("每年为 "),
                  b("60 名学生"),
                  t("讲授 R 语言实验课，并重写课程练习。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-academic-zh-skills",
      type: "skills",
      title: "技能",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-zh-skills-1",
          fields: { name: plain("R 与 tidyverse"), level: plain("Expert") },
        },
        {
          id: "persona-academic-zh-skills-2",
          fields: {
            name: plain("Python (pandas, scikit-learn)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-zh-skills-3",
          fields: { name: plain("统计建模"), level: plain("Expert") },
        },
        {
          id: "persona-academic-zh-skills-4",
          fields: {
            name: plain("水化学与实验室分析"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-academic-zh-skills-5",
          fields: {
            name: plain("GIS (QGIS, ArcGIS)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-zh-skills-6",
          fields: {
            name: plain("传感器网络与野外仪器"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-zh-skills-7",
          fields: { name: plain("基金申请书撰写"), level: plain("Advanced") },
        },
        {
          id: "persona-academic-zh-skills-8",
          fields: { name: plain("科技论文写作"), level: plain("Expert") },
        },
        {
          id: "persona-academic-zh-skills-9",
          fields: {
            name: plain("可复现研究 (Git, Quarto)"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-academic-zh-skills-10",
          fields: { name: plain("研究生指导"), level: plain("Advanced") },
        },
      ],
    },
    {
      id: "persona-academic-zh-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-academic-zh-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "persona-academic-zh-languages-2",
          fields: { name: plain("英语"), level: plain("Professional") },
        },
        {
          id: "persona-academic-zh-languages-3",
          fields: { name: plain("德语"), level: plain("Basic") },
        },
      ],
    },
  ],
};
