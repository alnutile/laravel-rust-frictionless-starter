import { Form, Head } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

import AppLayout from '../../layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout>
            <Head title="Log in" />
            <Card className="mx-auto max-w-sm">
                <CardHeader>
                    <h1 className="font-serif text-4xl">Log in</h1>
                </CardHeader>
                <CardContent>
                    <Form action="/login" method="post" className="flex flex-col gap-4">
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="email">Email</Label>
                                    <Input
                                        id="email"
                                        type="email"
                                        name="email"
                                        autoComplete="email"
                                        required
                                        aria-invalid={errors.email ? true : undefined}
                                    />
                                    {errors.email && <span className="text-sm text-destructive">{errors.email}</span>}
                                </div>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="password">Password</Label>
                                    <Input
                                        id="password"
                                        type="password"
                                        name="password"
                                        autoComplete="current-password"
                                        required
                                        aria-invalid={errors.password ? true : undefined}
                                    />
                                    {errors.password && (
                                        <span className="text-sm text-destructive">{errors.password}</span>
                                    )}
                                </div>
                                <div className="flex items-center gap-2">
                                    <Checkbox id="remember" name="remember" value="1" />
                                    <Label htmlFor="remember">Remember me</Label>
                                </div>
                                <Button type="submit" disabled={processing}>
                                    Log in
                                </Button>
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>
        </AppLayout>
    );
}
