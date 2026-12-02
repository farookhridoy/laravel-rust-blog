import { Form, Head, Link } from '@inertiajs/react';

import { Button, Input } from '../../components/form';
import BlogLayout from '../../layouts/BlogLayout';

export default function Login() {
    return (
        <BlogLayout>
            <Head title="Log in" />
            <h1 className="text-2xl font-semibold">Log in</h1>
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Input label="Email" name="email" type="email" autoComplete="username" error={errors.email} />
                        <Input
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            error={errors.password}
                        />
                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="1" /> Remember me
                        </label>
                        <Button disabled={processing}>Log in</Button>
                    </>
                )}
            </Form>
            <Link href="/forgot-password" className="text-sm underline">
                Forgot your password?
            </Link>
        </BlogLayout>
    );
}
