import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** 简体中文医疗类示例：赵敏，重症监护护士（成都）。 */
export const PERSONA_HEALTHCARE_ZH: Resume = {
  id: "persona-healthcare-zh",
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
      firstName: plain("敏"),
      lastName: plain("赵"),
      jobTitle: plain("重症监护护士"),
      email: plain("zhaomin@example.com"),
      phone: plain("+8618012345142"),
      city: plain("成都"),
      province: plain("四川"),
      country: plain("中国"),
    },
    links: [
      {
        id: "persona-healthcare-zh-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/zhaomin-rn",
      },
    ],
  },
  sections: [
    {
      id: "persona-healthcare-zh-summary",
      type: "summary",
      title: "个人简介",
      entries: [
        {
          id: "persona-healthcare-zh-summary-1",
          fields: {
            body: prose(
              p(
                t("拥有 "),
                b("7 年"),
                t(
                  "内外科重症监护一线护理经验的护士。熟练掌握机械通气、血管活性药物管理和心肺复苏抢救，在高压环境下始终保持",
                ),
                i("安全而沉稳的护理"),
                t("。带教新入职护士，并牵头科室项目以降低院内感染。"),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-zh-experience",
      type: "experience",
      title: "工作经历",
      entries: [
        {
          id: "persona-healthcare-zh-experience-1",
          fields: {
            title: plain("护士长，内科 ICU"),
            company: plain("成都市第一人民医院"),
            location: plain("成都"),
            companyContext: plain("拥有 640 张床位的三级甲等综合医院"),
            website: plain("cdyiyuan.example.com"),
            startDate: plain("Feb 2022"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("每个班次带领 "),
                  b("12 名护士"),
                  t("管理 24 张床位的病区，并按病情轻重和人员能力分配患者。"),
                ),
                li(
                  t(
                    "共同牵头导管护理集束化方案，12 个月内将中心静脉导管血流感染降低 ",
                  ),
                  b("38%"),
                  t("，从每千导管日 1.6 例降到 1.0 例。"),
                ),
                li(
                  t(
                    "参与快速反应和心肺复苏抢救，在目击心脏骤停中自主循环恢复率达 ",
                  ),
                  b("94%"),
                  t("，为团队最高纪录。"),
                ),
                li(
                  t("带教 "),
                  b("9 名新入职护士"),
                  t("，全部通过 12 周的能力考核。"),
                ),
                li(
                  t(
                    "指导家属看懂监护仪和护理计划，使病区家属满意度从 82 分提升到 ",
                  ),
                  b("91 分"),
                  t("。"),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-zh-experience-2",
          fields: {
            title: plain("责任护士，外科 ICU"),
            company: plain("蓉城大学附属医院"),
            location: plain("成都"),
            companyContext: plain("拥有 520 张床位的大学附属医院"),
            website: plain("rongcheng-hospital.example.com"),
            startDate: plain("Jul 2019"),
            endDate: plain("Jan 2022"),
            description: prose(
              ul(
                li(
                  t("每班护理 "),
                  b("2 名危重患者"),
                  t(
                    "，涉及心脏、胸外和移植术后，负责持续肾脏替代治疗与 ECMO 支持。",
                  ),
                ),
                li(
                  t("加入疫情支援小组，与呼吸治疗师配合，每班最多管理 "),
                  b("6 名俯卧位通气患者"),
                  t("。"),
                ),
                li(
                  t("设计疼痛与镇静评估清单，使平均机械通气时间缩短 "),
                  b("1.4 天"),
                  t("。"),
                ),
                li(
                  t(
                    "在电子病历中规范记录，连续 4 个季度的病历抽查错误率低于 2%。",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-zh-experience-3",
          fields: {
            title: plain("护士，内外科病房"),
            company: plain("锦江区人民医院"),
            location: plain("成都"),
            companyContext: plain("拥有 210 张床位的社区医院"),
            website: plain("jinjiang-hospital.example.com"),
            startDate: plain("Aug 2017"),
            endDate: plain("Jun 2019"),
            description: prose(
              ul(
                li(
                  t("在 32 张床位的病区护理 "),
                  b("5 至 6 名"),
                  t("患者，按时给药率高于 98%。"),
                ),
                li(
                  t("推行早期活动巡查，第一年使患者跌倒事件减少 "),
                  b("27%"),
                  t("。"),
                ),
                li(
                  t("向患者和照护者讲解出院计划，使病区 30 天再入院率降低 "),
                  b("11%"),
                  t("。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-zh-internship",
      type: "internship",
      title: "实习经历",
      entries: [
        {
          id: "persona-healthcare-zh-internship-1",
          fields: {
            title: plain("护理学生，心脏重症监护"),
            company: plain("成都市第一人民医院"),
            location: plain("成都"),
            companyContext: plain("三级甲等综合医院"),
            website: plain("cdyiyuan.example.com"),
            startDate: plain("Jan 2017"),
            endDate: plain("May 2017"),
            description: prose(
              ul(
                li(
                  t("在带教老师指导下完成 "),
                  b("180 学时"),
                  t("的心脏重症监护临床护理，照护术后患者。"),
                ),
                li(t("汇报谵妄预防的个案研究，被科室纳入新护士培训资料。")),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-zh-internship-2",
          fields: {
            title: plain("护理学生，急诊轮转"),
            company: plain("锦江区人民医院"),
            location: plain("成都"),
            companyContext: plain(""),
            website: plain(""),
            startDate: plain("Sep 2016"),
            endDate: plain("Dec 2016"),
            description: prose(
              ul(
                li(t("在 "), b("120 学时"), t("的带教下练习分诊和伤口护理。")),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-zh-organizations",
      type: "organizations",
      title: "社团经历",
      entries: [
        {
          id: "persona-healthcare-zh-organizations-1",
          fields: {
            role: plain("志愿护士"),
            organization: plain("社区健康义诊活动"),
            startDate: plain("Apr 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("每年春季组织免费血压和血糖筛查，服务约 "),
                  b("300 名"),
                  t("居民。"),
                ),
                li(t("将指标偏高的居民转介到社区卫生服务中心。")),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-zh-organizations-2",
          fields: {
            role: plain("急救培训讲师"),
            organization: plain("四川省护理学会"),
            startDate: plain("2018"),
            endDate: plain("2021"),
            description: prose(
              ul(
                li(
                  t("培训 "),
                  b("400 多名"),
                  t("居民掌握徒手心肺复苏和自动体外除颤器的使用。"),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-zh-education",
      type: "education",
      title: "教育背景",
      entries: [
        {
          id: "persona-healthcare-zh-education-1",
          fields: {
            institution: plain("四川大学华西护理学院"),
            degree: plain("硕士，护理学"),
            location: plain("成都"),
            startDate: plain("2021"),
            endDate: plain("2023"),
            details: prose(
              p(
                t(
                  "在职攻读，边工作边完成学业。毕业成果是面向 ICU 新护士的模拟培训课程，目前已在 2 家医院使用。参见",
                ),
                link("项目主页", "https://example.com/scu-nursing-master"),
                t("。"),
              ),
            ),
          },
        },
        {
          id: "persona-healthcare-zh-education-2",
          fields: {
            institution: plain("西南医科大学"),
            degree: plain("学士，护理学"),
            location: plain("泸州"),
            startDate: plain("2013"),
            endDate: plain("2017"),
            details: prose(
              p(
                t(
                  "以优异成绩毕业（绩点 3.8/4.0）。曾任护理学生会成员，并入选优秀学生荣誉组织。",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-zh-certifications",
      type: "certifications",
      title: "证书",
      entries: [
        {
          id: "persona-healthcare-zh-certifications-1",
          fields: {
            name: plain("护士执业资格证"),
            issuer: plain("四川省卫生健康委员会"),
            url: plain("wjw.sichuan.example.com/verify"),
          },
        },
        {
          id: "persona-healthcare-zh-certifications-2",
          fields: {
            name: plain("重症监护专科护士资格"),
            issuer: plain("中华护理学会"),
            url: plain("zhhlxh.example.com/certification"),
          },
        },
        {
          id: "persona-healthcare-zh-certifications-3",
          fields: {
            name: plain("Advanced Cardiovascular Life Support (ACLS)"),
            issuer: plain("American Heart Association"),
            url: plain("heart.example.com/acls"),
          },
        },
        {
          id: "persona-healthcare-zh-certifications-4",
          fields: {
            name: plain("Basic Life Support (BLS)"),
            issuer: plain("American Heart Association"),
            url: plain("heart.example.com/bls"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-zh-skills",
      type: "skills",
      title: "技能",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-zh-skills-1",
          fields: { name: plain("呼吸机管理"), level: plain("Expert") },
        },
        {
          id: "persona-healthcare-zh-skills-2",
          fields: { name: plain("血流动力学监测"), level: plain("Expert") },
        },
        {
          id: "persona-healthcare-zh-skills-3",
          fields: {
            name: plain("血管活性药与镇静药泵入"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-zh-skills-4",
          fields: {
            name: plain("持续肾脏替代治疗"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-zh-skills-5",
          fields: { name: plain("ECMO 床旁护理"), level: plain("Advanced") },
        },
        {
          id: "persona-healthcare-zh-skills-6",
          fields: {
            name: plain("快速反应与心肺复苏"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-healthcare-zh-skills-7",
          fields: {
            name: plain("电子病历系统"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-zh-skills-8",
          fields: {
            name: plain("患者与家属宣教"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-zh-skills-9",
          fields: {
            name: plain("临床带教与病区管理"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-healthcare-zh-skills-10",
          fields: {
            name: plain("感染防控集束化方案"),
            level: plain("Intermediate"),
          },
        },
      ],
    },
    {
      id: "persona-healthcare-zh-languages",
      type: "languages",
      title: "语言能力",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-healthcare-zh-languages-1",
          fields: { name: plain("普通话"), level: plain("Native") },
        },
        {
          id: "persona-healthcare-zh-languages-2",
          fields: { name: plain("英语"), level: plain("Professional") },
        },
        {
          id: "persona-healthcare-zh-languages-3",
          fields: { name: plain("中国手语"), level: plain("Basic") },
        },
      ],
    },
  ],
};
