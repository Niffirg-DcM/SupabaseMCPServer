pipeline {
    agent {
        kubernetes {
        yaml '''
    apiVersion: v1
    kind: Pod
    spec:
    containers:
        - name: rust
        image: rust:latest
        command:
            - sleep
        args:
            - 99d
    '''
        }
    }

    options {
        buildDiscarder(logRotator(numToKeepStr: '20'))
        disableConcurrentBuilds()
        timeout(time: 15, unit: 'MINUTES')
    }

    environment {
        PATH = "${env.HOME}/.cargo/bin:${env.PATH}"
        CARGO_TERM_COLOR = 'always'
    }

    stages {
        stage('Toolchain Info') {
            steps {
                sh '''
                    rustc --version
                    cargo --version
                    cargo clippy --version
                    rustfmt --version
                    make --version
                '''
            }
        }

        stage('Format Check') {
            steps {
                sh 'make fmt-check'
            }
        }

        stage('Lint') {
            steps {
                sh 'make clippy'
            }
        }

        stage('Test') {
            steps {
                sh 'make test'
            }
        }

        stage('Build') {
            steps {
                sh 'make build'
            }
        }
    }

    post {
        success {
            echo 'Pipeline succeeded: format check, lint, tests, and build all passed.'
        }
        failure {
            echo 'Pipeline failed: inspect the failing stage logs above.'
        }
    }
}
