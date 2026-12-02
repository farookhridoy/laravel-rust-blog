import { Form, Head } from '@inertiajs/react';

import { Button, Input } from '../../components/form';
import BlogLayout from '../../layouts/BlogLayout';

export default function ForgotPassword() {
    return (
        <BlogLayout>
            <Head title="Forgot password" />
            <h1 className="text-2xl font-semibold">Forgot password</h1>
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Input label="Email" name="email" type="email" autoComplete="username" error={errors.email} />
                        <Button disabled={processing}>Email me a reset link</Button>
                    </>
                )}
            </Form>
        </BlogLayout>
    );
}
