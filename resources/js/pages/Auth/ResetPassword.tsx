import { Form, Head } from '@inertiajs/react';

import { Button, Input } from '../../components/form';
import BlogLayout from '../../layouts/BlogLayout';

export default function ResetPassword({ token, email }: { token: string; email: string }) {
    return (
        <BlogLayout>
            <Head title="Reset password" />
            <h1 className="text-2xl font-semibold">Reset password</h1>
            <Form action="/reset-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <Input
                            label="Email"
                            name="email"
                            type="email"
                            defaultValue={email}
                            readOnly
                            autoComplete="username"
                            error={errors.email}
                        />
                        <Input
                            label="New password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            error={errors.password}
                        />
                        <Input
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                        />
                        <Button disabled={processing}>Reset password</Button>
                    </>
                )}
            </Form>
        </BlogLayout>
    );
}
