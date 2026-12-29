import { MonthYearMenuColumn } from "./month-year-menu-column";
import {
  formatMonthYear,
  MONTHS,
  parseMonthYear,
  YEARS,
} from "./month-year-menu-data";

interface MonthYearMenuColumnsProps {
  value: string | undefined;
  onChange: (value: string) => void;
}

/** The months and the years side by side, inside a dropdown menu. */
export function MonthYearMenuColumns(props: MonthYearMenuColumnsProps) {
  const selected = parseMonthYear(props.value);

  return (
    <div className="flex">
      <MonthYearMenuColumn
        className="w-36"
        options={MONTHS}
        value={selected.month}
        onSelect={(month) =>
          props.onChange(formatMonthYear(month, selected.year))
        }
      />
      <div className="w-px shrink-0 bg-border" />
      <MonthYearMenuColumn
        className="w-24"
        options={YEARS}
        value={selected.year}
        onSelect={(year) =>
          props.onChange(formatMonthYear(selected.month, year))
        }
      />
    </div>
  );
}
