import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../../wayfinder'
/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
const WebFormSubmissionController = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: WebFormSubmissionController.url(args, options),
    method: 'post',
})

WebFormSubmissionController.definition = {
    methods: ["post"],
    url: '/f/{token}',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
WebFormSubmissionController.url = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { token: args }
    }

    if (Array.isArray(args)) {
        args = {
            token: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        token: args.token,
    }

    return WebFormSubmissionController.definition.url
            .replace('{token}', parsedArgs.token.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
WebFormSubmissionController.post = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: WebFormSubmissionController.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
const WebFormSubmissionControllerForm = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: WebFormSubmissionController.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
WebFormSubmissionControllerForm.post = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: WebFormSubmissionController.url(args, options),
    method: 'post',
})

WebFormSubmissionController.form = WebFormSubmissionControllerForm

export default WebFormSubmissionController