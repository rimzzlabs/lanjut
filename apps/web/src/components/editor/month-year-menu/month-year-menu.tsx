import { Button } from "@lanjut/ui/components/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuTrigger,
} from "@lanjut/ui/components/dropdown-menu";
import { cn } from "@lanjut/ui/lib/utils";
import { CaretDownIcon } from "@phosphor-icons/react";
import { MonthYearMenuColumns } from "./month-year-menu-columns";

interface MonthYearMenuProps {
  value: string | undefined;
  onChange: (value: string) => void;
  onClose?: () => void;
  placeholder?: string;
  id?: string;
}

export function MonthYearMenu(props: MonthYearMenuProps) {
  return (
    <DropdownMenu
      onOpenChange={(open) => {
        if (!open) props.onClose?.();
      }}
    >
      <DropdownMenuTrigger
        render={
          <Button
            id={props.id}
            type="button"
            variant="outline"
            className={cn(
              "w-full justify-between font-normal",
              !props.value && "text-muted-foreground",
            )}
          >
            {props.value || props.placeholder}
            <CaretDownIcon className="text-muted-foreground" />
          </Button>
        }
      />
      {/* Two fixed-width columns side by side; the popup sizes to their sum
          (w-auto overrides the default anchor-width) so they never overlap. */}
      <DropdownMenuContent className="w-auto overflow-hidden p-0">
        <MonthYearMenuColumns value={props.value} onChange={props.onChange} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
