import { ScrollArea } from "@lanjut/ui/components/scroll-area";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@lanjut/ui/components/tabs";
import type { Control } from "react-hook-form";
import { useTranslations } from "use-intl";
import type { ApplicationForm } from "@/lib/forms/application";
import { TrackerDetailsTab } from "./tracker-details-tab";
import { TrackerLongField } from "./tracker-long-field";
import { TrackerMatch } from "./tracker-match";
import { TrackerTabFade } from "./tracker-tab-fade";
import type { ApplicationMatch } from "./use-application-match";

export type TrackerTab = "details" | "match" | "notes";

const TABS: ReadonlyArray<TrackerTab> = ["details", "match", "notes"];

interface TrackerFormTabsProps {
  control: Control<ApplicationForm>;
  tab: TrackerTab;
  onTabChange: (tab: TrackerTab) => void;
  match: ApplicationMatch;
  onResumeChange: (resumeId: string) => void;
  onWriteLetter: () => Promise<void>;
}

function TrackerTabLabel(props: { tab: TrackerTab; match: ApplicationMatch }) {
  const t = useTranslations("tracker.tabs");
  const score =
    props.tab === "match" && props.match.kind === "report"
      ? props.match.report.score
      : null;

  return (
    <>
      {t(props.tab)}
      {score !== null && (
        <span className="text-muted-foreground tabular-nums">{score}%</span>
      )}
    </>
  );
}

/**
 * The form one concern at a time: the details, the match, the notes. The
 * Match tab carries the score, so it reads without opening it.
 */
export function TrackerFormTabs(props: TrackerFormTabsProps) {
  const t = useTranslations("tracker");

  return (
    <Tabs
      value={props.tab}
      onValueChange={(value) => props.onTabChange(value as TrackerTab)}
      className="grid min-h-0 grid-rows-[auto_minmax(0,1fr)] gap-0"
    >
      <div className="border-b px-4 sm:px-6">
        <TabsList variant="line" className="h-10 w-full justify-start gap-4">
          {TABS.map((tab) => (
            <TabsTrigger key={tab} value={tab} className="flex-none px-0">
              <TrackerTabLabel tab={tab} match={props.match} />
            </TabsTrigger>
          ))}
        </TabsList>
      </div>
      <ScrollArea className="min-h-0">
        <div className="p-4 sm:p-6">
          <TabsContent value="details">
            <TrackerTabFade>
              <TrackerDetailsTab
                control={props.control}
                onResumeChange={props.onResumeChange}
                onWriteLetter={props.onWriteLetter}
              />
            </TrackerTabFade>
          </TabsContent>
          <TabsContent value="match">
            <TrackerTabFade>
              <div className="flex flex-col gap-6">
                <TrackerLongField
                  control={props.control}
                  name="postingText"
                  label={t("form.postingText")}
                  hint={t("form.postingTextHint")}
                />
                <TrackerMatch match={props.match} />
              </div>
            </TrackerTabFade>
          </TabsContent>
          <TabsContent value="notes">
            <TrackerTabFade>
              <TrackerLongField
                control={props.control}
                name="notes"
                label={t("form.notes")}
                placeholder={t("form.notesPlaceholder")}
                hideLabel
              />
            </TrackerTabFade>
          </TabsContent>
        </div>
      </ScrollArea>
    </Tabs>
  );
}
