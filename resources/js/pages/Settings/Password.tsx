import { Form, Head } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

import AppLayout from '../../layouts/AppLayout';

export default function Password() {
    return (
        <AppLayout>
            <Head title="Change password" />
            <Card className="mx-auto max-w-sm">
                <CardHeader>
                    <h1 className="font-serif text-4xl">Change password</h1>
                </CardHeader>
                <CardContent>
                    <Form
                        action="/settings/password"
                        method="put"
                        resetOnSuccess
                        resetOnError
                        className="flex flex-col gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="current_password">Current password</Label>
                                    <Input
                                        id="current_password"
                                        type="password"
                                        name="current_password"
                                        autoComplete="current-password"
                                        required
                                        aria-invalid={errors.current_password ? true : undefined}
                                    />
                                    {errors.current_password && (
                                        <span className="text-sm text-destructive">{errors.current_password}</span>
                                    )}
                                </div>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="password">New password</Label>
                                    <Input
                                        id="password"
                                        type="password"
                                        name="password"
                                        autoComplete="new-password"
                                        required
                                        aria-invalid={errors.password ? true : undefined}
                                    />
                                    {errors.password && (
                                        <span className="text-sm text-destructive">{errors.password}</span>
                                    )}
                                </div>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="password_confirmation">Confirm new password</Label>
                                    <Input
                                        id="password_confirmation"
                                        type="password"
                                        name="password_confirmation"
                                        autoComplete="new-password"
                                        required
                                    />
                                </div>
                                <Button type="submit" disabled={processing}>
                                    Update password
                                </Button>
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>
        </AppLayout>
    );
}
