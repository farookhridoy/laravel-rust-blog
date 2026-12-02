import type { ComponentProps, ReactNode } from 'react';

export const inputClass = 'w-full rounded border border-zinc-300 bg-white px-3 py-2 text-sm';

export function Field({ label, error, children }: { label: string; error?: string; children: ReactNode }) {
    return (
        <label className="flex flex-col gap-1 text-sm font-medium">
            {label}
            {children}
            {error && <span className="font-normal text-red-600">{error}</span>}
        </label>
    );
}

export function Input({ label, error, ...props }: ComponentProps<'input'> & { label: string; error?: string }) {
    return (
        <Field label={label} error={error}>
            <input className={inputClass} {...props} />
        </Field>
    );
}

export function Button({ children, ...props }: ComponentProps<'button'>) {
    return (
        <button
            type="submit"
            className="cursor-pointer self-start rounded bg-zinc-900 px-4 py-2 text-sm text-white disabled:opacity-50"
            {...props}
        >
            {children}
        </button>
    );
}
