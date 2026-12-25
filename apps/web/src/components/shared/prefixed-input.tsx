import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupText,
} from "@lanjut/ui/components/input-group";

interface PrefixedInputProps {
  prefix: string;
  value: string;
  onChange: (value: string) => void;
  onBlur?: () => void;
  placeholder?: string;
  "aria-label"?: string;
}

/**
 * A text field after a fixed start, such as `github.com/`. The start is
 * shown only: the caller decides what it stores.
 */
export function PrefixedInput(props: PrefixedInputProps) {
  return (
    // Tighten the gap between the prefix and the input (default is pl-1.5).
    <InputGroup className="has-[>[data-align=inline-start]]:[&>input]:pl-0">
      <InputGroupAddon className="max-w-[60%] pr-0">
        <InputGroupText className="truncate">{props.prefix}</InputGroupText>
      </InputGroupAddon>
      <InputGroupInput
        aria-label={props["aria-label"]}
        value={props.value}
        placeholder={props.placeholder}
        autoComplete="off"
        onChange={(event) => props.onChange(event.target.value)}
        onBlur={props.onBlur}
      />
    </InputGroup>
  );
}
