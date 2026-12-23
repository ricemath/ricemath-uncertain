package com.ricemath.uncertain;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Set;
import java.util.stream.Collectors;
import java.util.stream.IntStream;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;
import org.w3c.dom.NodeList;

/** Offline checks of Central metadata, version, source jars and javadoc jars. */
public final class PackagingTest {
    private PackagingTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static String text(Element root, String tag) {
        NodeList nodes = root.getElementsByTagNameNS("*", tag);
        require(nodes.getLength() > 0, "POM missing " + tag);
        String value = nodes.item(0).getTextContent().strip();
        require(!value.isEmpty(), "POM empty " + tag);
        return value;
    }

    /**
     * Checks the POM against the crate version and Central metadata requirements.
     * @param args unused
     * @throws Exception for malformed XML or missing metadata
     */
    public static void main(String[] args) throws Exception {
        DocumentBuilderFactory factory = DocumentBuilderFactory.newInstance();
        factory.setNamespaceAware(true);
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Element root = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile()).getDocumentElement();
        require(root.getNamespaceURI().equals("http://maven.apache.org/POM/4.0.0"), "POM namespace");
        require(text(root, "modelVersion").equals("4.0.0"), "POM model");
        require(text(root, "groupId").equals("com.ricemath"), "groupId");
        require(text(root, "artifactId").equals("ricemath-uncertain"), "artifactId");
        String version = Files.readAllLines(Path.of("Cargo.toml")).stream()
                .filter(line -> line.startsWith("version = \"")).findFirst().orElseThrow().split("\"")[1];
        require(text(root, "version").equals(version), "POM version differs from Cargo.toml");
        for (String tag : Set.of("name", "description", "url", "licenses", "developers", "scm")) {
            text(root, tag);
        }
        require(text(root, "url").equals("https://ricemath.com"), "project URL");
        require(root.getElementsByTagNameNS("*", "dependency").getLength() == 0, "no dependencies allowed");
        NodeList licenses = root.getElementsByTagNameNS("*", "license");
        Set<String> names = IntStream.range(0, licenses.getLength())
                .mapToObj(i -> text((Element) licenses.item(i), "name")).collect(Collectors.toSet());
        require(names.equals(Set.of("MIT License", "Apache License, Version 2.0")), "both licenses required");
        for (int i = 0; i < licenses.getLength(); i++) {
            text((Element) licenses.item(i), "url");
        }
        Element developer = (Element) root.getElementsByTagNameNS("*", "developer").item(0);
        text(developer, "id");
        text(developer, "name");
        text(developer, "url");
        Element scm = (Element) root.getElementsByTagNameNS("*", "scm").item(0);
        text(scm, "connection");
        text(scm, "developerConnection");
        text(scm, "url");
        Set<String> goals = IntStream.range(0, root.getElementsByTagNameNS("*", "goal").getLength())
                .mapToObj(i -> root.getElementsByTagNameNS("*", "goal").item(i).getTextContent()).collect(Collectors.toSet());
        require(goals.containsAll(Set.of("jar-no-fork", "jar")), "source and javadoc jars required");
        require(text(root, "maven.compiler.release").equals("22"), "Java release");
        System.out.println("PackagingTest ok: Central metadata, both licenses, no dependencies, version " + version);
    }
}
