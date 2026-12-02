import { Form, Head } from '@inertiajs/react';

import { Button, Input } from '../../components/form';
import BlogLayout from '../../layouts/BlogLayout';

export default function Register() {
    return (
        <BlogLayout>
            <Head title="Register" />
            <h1 className="text-2xl font-semibold">Register</h1>
            <Form action="/register" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Input label="Name" name="name" autoComplete="name" error={errors.name} />
                        <Input label="Email" name="email" type="email" autoComplete="username" error={errors.email} />
                        <Input
                            label="Password"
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
                        <Button disabled={processing}>Create account</Button>
                    </>
                )}
            </Form>
        </BlogLayout>
    );
}
