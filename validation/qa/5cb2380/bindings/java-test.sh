#!/usr/bin/env bash
set -euo pipefail
s=/workspace/scratch
t=$s/horizon/binding-check
q=$s/horizon/qa/5cb2380/bindings
cd "$t/matcher_java"
export JAVA_HOME="$s/bind-java/dist/usr/lib/jvm/java-21-openjdk-amd64"
export PATH="$JAVA_HOME/bin:$PATH"
export MAVEN_USER_HOME="$s/bind-java/m2"
export MAVEN_OPTS="-XX:ActiveProcessorCount=1"
mvn=$MAVEN_USER_HOME/wrapper/dists/apache-maven-3.9.16-bin/4200fbc6/apache-maven-3.9.16/bin/mvn
"$mvn" --version
javac --help | grep -A3 '  --release <release>'
grep -F '<maven.compiler.release>17</maven.compiler.release>' pom.xml
"$mvn" --offline --batch-mode -Dmaven.repo.local="$MAVEN_USER_HOME/repository" -Dmatcher.native.dir="$s/bind-java/release" test
javap -verbose target/classes/com/matcherjava/Matcher.class |grep 'major version'
git diff --exit-code -- pom.xml
