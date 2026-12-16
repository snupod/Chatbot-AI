import { useState } from 'react';

/** Input kata sandi dengan tombol lihat/sembunyi. */
export default function PasswordInput({
    id,
    autoComplete,
    required,
    disabled,
    maxLength,
    value,
    onChange,
    placeholder,
}: {
    id: string;
    autoComplete?: string;
    required?: boolean;
    disabled?: boolean;
    maxLength?: number;
    value: string;
    onChange: (value: string) => void;
    placeholder?: string;
}) {
    const [show, setShow] = useState(false);
    return (
        <div className="relative">
            <input
                id={id}
                type={show ? 'text' : 'password'}
                autoComplete={autoComplete}
                required={required}
                disabled={disabled}
                maxLength={maxLength}
                value={value}
                onChange={(e) => onChange(e.target.value)}
                placeholder={placeholder}
                className="h-11 w-full rounded-lg border border-[#1c2735] bg-[#0a0e13] px-3 pr-11 text-sm outline-none focus:border-[#14b8a6] disabled:opacity-60"
            />
            <button
                type="button"
                className="absolute inset-y-0 right-0 grid w-11 place-items-center text-xs text-[#5b6b7d] hover:text-[#aebccb]"
                aria-label={show ? 'Sembunyikan kata sandi' : 'Lihat kata sandi'}
                onClick={() => setShow((v) => !v)}
            >
                {show ? 'Sembunyi' : 'Lihat'}
            </button>
        </div>
    );
}
