import { Children, cloneElement, forwardRef, isValidElement, useId } from "react";
import type {
  InputHTMLAttributes,
  ReactElement,
  ReactNode,
  SelectHTMLAttributes,
  TextareaHTMLAttributes,
} from "react";
import { cn } from "../../lib/cn";

export const inputClass =
  "w-full rounded-xl border border-line bg-bg/55 px-3 text-sm text-text placeholder:text-subtle transition-colors focus:border-accent/50 focus:outline-none focus:ring-2 focus:ring-accent/20 disabled:cursor-not-allowed disabled:opacity-50";

export const Input = forwardRef<
  HTMLInputElement,
  InputHTMLAttributes<HTMLInputElement>
>(function Input({ className, ...props }, ref) {
  return (
    <input ref={ref} className={cn(inputClass, "h-10", className)} {...props} />
  );
});

export const Textarea = forwardRef<
  HTMLTextAreaElement,
  TextareaHTMLAttributes<HTMLTextAreaElement>
>(function Textarea({ className, ...props }, ref) {
  return (
    <textarea
      ref={ref}
      className={cn(inputClass, "min-h-[88px] py-2.5", className)}
      {...props}
    />
  );
});

export const Select = forwardRef<
  HTMLSelectElement,
  SelectHTMLAttributes<HTMLSelectElement>
>(function Select({ className, children, ...props }, ref) {
  return (
    <select
      ref={ref}
      className={cn(inputClass, "h-10 appearance-none pr-8", className)}
      {...props}
    >
      {children}
    </select>
  );
});

export function Field({
  label,
  hint,
  error,
  children,
  className,
}: {
  label: string;
  hint?: string;
  error?: string;
  children: ReactNode;
  className?: string;
}) {
  const baseId = useId();
  const controlId = `${baseId}-control`;
  const messageId = `${baseId}-message`;
  const items = Children.toArray(children);
  const first = items[0];
  const firstElement = isValidElement<Record<string, unknown>>(first)
    ? (first as ReactElement<Record<string, unknown>>)
    : null;
  const isFormControl =
    firstElement !== null &&
    (firstElement.type === Input ||
      firstElement.type === Textarea ||
      firstElement.type === Select ||
      (typeof firstElement.type === "string" &&
        ["input", "textarea", "select"].includes(firstElement.type)));
  const existingId =
    isFormControl && typeof firstElement.props.id === "string"
      ? firstElement.props.id
      : null;
  const htmlFor = isFormControl ? existingId ?? controlId : undefined;
  const describedBy = error || hint ? messageId : undefined;
  const cloned = isFormControl
    ? cloneElement(firstElement, {
        id: htmlFor,
        "aria-describedby":
          [
            typeof firstElement.props["aria-describedby"] === "string"
              ? firstElement.props["aria-describedby"]
              : null,
            describedBy,
          ]
            .filter(Boolean)
            .join(" ") || undefined,
        "aria-invalid": error ? true : firstElement.props["aria-invalid"],
      })
    : first;
  const rest = isFormControl ? items.slice(1) : items;

  return (
    <div className={cn("block", className)}>
      <label
        htmlFor={htmlFor}
        className="mb-1.5 block text-[12px] font-medium text-muted"
      >
        {label}
      </label>
      {cloned}
      {rest}
      {error ? (
        <p
          id={messageId}
          role="alert"
          className="mt-1.5 block text-[11.5px] text-danger"
        >
          {error}
        </p>
      ) : hint ? (
        <p
          id={messageId}
          className="mt-1.5 block text-[11.5px] leading-relaxed text-subtle"
        >
          {hint}
        </p>
      ) : null}
    </div>
  );
}
