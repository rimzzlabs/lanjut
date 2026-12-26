import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupText,
} from "@lanjut/ui/components/input-group";
import { S } from "@mobily/ts-belt";
import type { ReactNode } from "react";

interface UrlInputProps {
  id?: string;
  "aria-describedby"?: string;
  "aria-label"?: string;
  "aria-invalid"?: boolean;
  value: string;
  placeholder?: string;
  onChange: (value: string) => void;
  onBlur?: () => void;
  /** An addon at the end, such as a button that opens the link. */
  end?: ReactNode;
}

/**
 * URL field with a fixed `https://` prefix so the user only types their domain.
 * The scheme is presentational (never part of the stored value); a leading
 * scheme in an existing value is stripped for display so it can't double up.
 */
export function UrlInput(props: UrlInputProps) {
  const display = S.replaceByRe(props.value, /^https?:\/\//i, "");
  return (
    // Tighten the gap between the prefix and the input (default is pl-1.5).
    <InputGroup className="has-[>[data-align=inline-start]]:[&>input]:pl-0">
      <InputGroupAddon className="pr-0">
        <InputGroupText>https://</InputGroupText>
      </InputGroupAddon>
      <InputGroupInput
        id={props.id}
        aria-describedby={props["aria-describedby"]}
        aria-label={props["aria-label"]}
        aria-invalid={props["aria-invalid"] || undefined}
        value={display}
        type="text"
        inputMode="url"
        autoComplete="off"
        autoCapitalize="none"
        spellCheck={false}
        placeholder={props.placeholder}
        onChange={(event) => props.onChange(event.target.value)}
        onBlur={props.onBlur}
      />
      {props.end}
    </InputGroup>
  );
}
