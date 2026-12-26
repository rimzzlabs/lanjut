import { b, i, li, link, p, plain, prose, t, ul } from "../seed-runs";
import type { Resume } from "../types";
import { CURRENT_SCHEMA_VERSION } from "../types";

/** English persona: Emily Clarke, secondary school mathematics teacher in Leeds. */
export const PERSONA_EDUCATION_EN: Resume = {
  id: "persona-education-en",
  schemaVersion: CURRENT_SCHEMA_VERSION,
  title: "Untitled resume",
  templateId: "awal",
  language: "en",
  showIcons: true,
  sectionSpacing: 0,
  letterSpacing: 0,
  createdAt: "2026-01-01T00:00:00.000Z",
  updatedAt: "2026-01-01T00:00:00.000Z",
  header: {
    fields: {
      firstName: plain("Emily"),
      lastName: plain("Clarke"),
      jobTitle: plain("Secondary School Mathematics Teacher"),
      email: plain("emily.clarke@example.com"),
      phone: plain("+447700900123"),
      city: plain("Leeds"),
      province: plain("West Yorkshire"),
      country: plain("United Kingdom"),
    },
    links: [
      {
        id: "persona-education-en-link-linkedin",
        platform: "linkedin",
        url: "linkedin.com/in/emilyclarke",
      },
      {
        id: "persona-education-en-link-youtube",
        platform: "youtube",
        url: "youtube.com/@whitfieldmaths",
      },
    ],
  },
  sections: [
    {
      id: "persona-education-en-summary",
      type: "summary",
      title: "Summary",
      entries: [
        {
          id: "persona-education-en-summary-1",
          fields: {
            body: prose(
              p(
                t("Secondary mathematics teacher with "),
                b("9 years"),
                t(
                  " of classroom experience across Key Stages 3 to 5, including A-level Further Maths. Known for ",
                ),
                i("clear explanations"),
                t(
                  " and data-led planning that lift results: my classes have beaten their target grades for six years in a row. Confident leading a department, mentoring trainee teachers, and building revision resources that students actually use.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-en-experience",
      type: "experience",
      title: "Experience",
      entries: [
        {
          id: "persona-education-en-experience-1",
          fields: {
            title: plain("Head of Mathematics"),
            company: plain("Ashgrove Academy"),
            location: plain("Leeds, United Kingdom"),
            companyContext: plain(
              "Mixed secondary academy with 1,150 students",
            ),
            website: plain("ashgrove.example.com"),
            startDate: plain("Sep 2021"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Lead a department of "),
                  b("9 teachers"),
                  t(" and set the maths curriculum for "),
                  b("1,150 students"),
                  t(" in Years 7 to 13."),
                ),
                li(
                  t(
                    "Raised the share of Year 11 students at grade 5 or above in GCSE maths from ",
                  ),
                  b("61%"),
                  t(" to "),
                  b("78%"),
                  t(" in three years."),
                ),
                li(
                  t(
                    "Introduced termly low-stakes quizzes and gap analysis, cutting the attainment gap for pupil premium students by ",
                  ),
                  b("11 points"),
                  t("."),
                ),
                li(
                  t("Launched an A-level Further Maths course, with "),
                  b("24 students"),
                  t(" enrolled in the first two years and every one passing."),
                ),
                li(
                  t(
                    "Mentor early career teachers and run weekly department planning, with staff retention at ",
                  ),
                  b("100%"),
                  t(" over two years."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-en-experience-2",
          fields: {
            title: plain("Mathematics Teacher"),
            company: plain("Brookfield High School"),
            location: plain("Bradford, United Kingdom"),
            companyContext: plain(""),
            website: plain("brookfield.example.com"),
            startDate: plain("Sep 2017"),
            endDate: plain("Aug 2021"),
            description: prose(
              ul(
                li(
                  t("Taught GCSE and A-level maths to five classes of up to "),
                  b("30 students"),
                  t(
                    ", with value-added scores above the national average each year.",
                  ),
                ),
                li(
                  t("Built a bank of "),
                  b("400+"),
                  t(
                    " worksheets and worked solutions, now used across the school's three feeder primaries.",
                  ),
                ),
                li(
                  t("Ran a weekly after-school clinic that helped "),
                  b("85%"),
                  t(" of attendees move up at least one grade."),
                ),
                li(
                  t("Recorded short walkthroughs for the school channel, "),
                  link("Clarke Maths", "https://youtube.com/@whitfieldmaths"),
                  t(", with over 40,000 views."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-en-experience-3",
          fields: {
            title: plain("Newly Qualified Teacher of Mathematics"),
            company: plain("Northmoor Grammar School"),
            location: plain("York, United Kingdom"),
            companyContext: plain(""),
            website: plain("northmoor.example.com"),
            startDate: plain("Sep 2015"),
            endDate: plain("Aug 2017"),
            description: prose(
              ul(
                li(
                  t(
                    "Completed the induction programme with every observation graded good or outstanding.",
                  ),
                ),
                li(
                  t(
                    "Taught Years 7 to 11 and raised the average end-of-year test score of my Year 9 sets by ",
                  ),
                  b("9%"),
                  t("."),
                ),
                li(
                  t(
                    "Co-ordinated the UK Maths Challenge entry, doubling participation to ",
                  ),
                  b("140 students"),
                  t("."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-en-education",
      type: "education",
      title: "Education",
      entries: [
        {
          id: "persona-education-en-education-1",
          fields: {
            institution: plain("University of Eastmere"),
            degree: plain("PGCE in Secondary Mathematics"),
            location: plain("Leeds, United Kingdom"),
            startDate: plain("2014"),
            endDate: plain("2015"),
            details: prose(
              p(
                t(
                  "Awarded with distinction. Placements in two comprehensive schools, with a research project on retrieval practice in Year 10.",
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-en-education-2",
          fields: {
            institution: plain("University of Eastmere"),
            degree: plain("BSc in Mathematics"),
            location: plain("Leeds, United Kingdom"),
            startDate: plain("2011"),
            endDate: plain("2014"),
            details: prose(
              p(
                t(
                  "First class honours. Final-year dissertation on graph theory and its use in timetabling.",
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-en-certifications",
      type: "certifications",
      title: "Certifications",
      entries: [
        {
          id: "persona-education-en-certifications-1",
          fields: {
            name: plain("Qualified Teacher Status (QTS)"),
            issuer: plain("Department for Education"),
            url: plain("gov.uk/guidance/qualified-teacher-status-qts"),
          },
        },
        {
          id: "persona-education-en-certifications-2",
          fields: {
            name: plain("Level 2 Safeguarding Lead Training"),
            issuer: plain("Yorkshire Education Partnership"),
            url: plain("ype.example.com/safeguarding"),
          },
        },
        {
          id: "persona-education-en-certifications-3",
          fields: {
            name: plain("NPQ Middle Leadership"),
            issuer: plain("Northern Teaching Alliance"),
            url: plain("nta.example.com/npq"),
          },
        },
      ],
    },
    {
      id: "persona-education-en-organizations",
      type: "organizations",
      title: "Organizations",
      entries: [
        {
          id: "persona-education-en-organizations-1",
          fields: {
            role: plain("Coach"),
            organization: plain("Leeds Schools Maths Olympiad Team"),
            startDate: plain("Jan 2019"),
            endDate: plain("Present"),
            description: prose(
              ul(
                li(
                  t("Coach a squad of "),
                  b("16 students"),
                  t(
                    " who placed in the regional top three for four consecutive years.",
                  ),
                ),
                li(
                  t(
                    "Write the weekly problem sets and run monthly mock rounds.",
                  ),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-en-organizations-2",
          fields: {
            role: plain("Volunteer Tutor"),
            organization: plain("Aire Valley Homework Club"),
            startDate: plain("2015"),
            endDate: plain("2018"),
            description: prose(
              ul(
                li(
                  t("Tutored "),
                  b("12 pupils"),
                  t(" each term in maths and study skills."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-en-training",
      type: "custom",
      title: "Training delivered",
      variant: "list",
      entries: [
        {
          id: "persona-education-en-training-1",
          fields: {
            title: plain("Retrieval Practice in the Maths Classroom"),
            subtitle: plain("Yorkshire Teaching School Hub"),
            startDate: plain("Mar 2024"),
            endDate: plain("Mar 2024"),
            description: prose(
              ul(
                li(
                  t("Half-day workshop for "),
                  b("60 teachers"),
                  t(", rated 4.8 out of 5 by attendees."),
                ),
              ),
            ),
          },
        },
        {
          id: "persona-education-en-training-2",
          fields: {
            title: plain("Early Career Teacher Mentoring"),
            subtitle: plain("Ashgrove Academy"),
            startDate: plain("Sep 2022"),
            endDate: plain("Jul 2024"),
            description: prose(
              ul(
                li(
                  t("Ran a "),
                  b("12-session"),
                  t(" programme for 7 trainee and early career teachers."),
                ),
              ),
            ),
          },
        },
      ],
    },
    {
      id: "persona-education-en-skills",
      type: "skills",
      title: "Skills",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-en-skills-1",
          fields: { name: plain("Curriculum design"), level: plain("Expert") },
        },
        {
          id: "persona-education-en-skills-2",
          fields: {
            name: plain("GCSE and A-level maths"),
            level: plain("Expert"),
          },
        },
        {
          id: "persona-education-en-skills-3",
          fields: {
            name: plain("Assessment and data analysis"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-en-skills-4",
          fields: {
            name: plain("Classroom management"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-en-skills-5",
          fields: {
            name: plain("Differentiation and SEND support"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-en-skills-6",
          fields: {
            name: plain("Teacher mentoring"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-en-skills-7",
          fields: {
            name: plain("GeoGebra and Desmos"),
            level: plain("Advanced"),
          },
        },
        {
          id: "persona-education-en-skills-8",
          fields: {
            name: plain("Microsoft Excel"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-en-skills-9",
          fields: {
            name: plain("Video lesson production"),
            level: plain("Intermediate"),
          },
        },
        {
          id: "persona-education-en-skills-10",
          fields: {
            name: plain("Parent communication"),
            level: plain("Advanced"),
          },
        },
      ],
    },
    {
      id: "persona-education-en-languages",
      type: "languages",
      title: "Languages",
      columns: 2,
      showProficiency: true,
      entries: [
        {
          id: "persona-education-en-languages-1",
          fields: { name: plain("English"), level: plain("Native") },
        },
        {
          id: "persona-education-en-languages-2",
          fields: { name: plain("French"), level: plain("Intermediate") },
        },
        {
          id: "persona-education-en-languages-3",
          fields: { name: plain("Spanish"), level: plain("Basic") },
        },
      ],
    },
  ],
};
